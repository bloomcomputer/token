use std::{ffi::OsStr, path::PathBuf, str::FromStr};

use tokenizers::tokenizer::Tokenizer;

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_core_ml::{MLFeatureProvider, MLModel};
use objc2_foundation::{NSString, NSURL};

use maplit::hashmap;
use thiserror::Error;

use crate::coreml::MultiArray;

use super::coreml::{CoreMLError, FeatureProvider, FeatureProviderValue};

const TOKEN_LENGTH: usize = 512;

pub struct SnowflakeEmbedModelOutput {
    /// If we generalize this library in the future, we'll likely need some sort
    /// of tensor implementation.
    pub embedding: Vec<f32>,
}

#[derive(Error, Debug)]
pub enum SnowflakeEmbedModelError {
    #[error("Path is not valid: {0}")]
    PathNotValid(PathBuf),
    #[error("Path is not a directory with .mlmodelc: {0}")]
    PathNotMLModelC(PathBuf), // Not a CoreML model.

    #[error("Error tokenizing text")]
    TokenizerError(tokenizers::Error),

    #[error("Feature value not found in inference output: {0}")]
    FeatureValueNotFound(String),
    #[error("Feature value is not an MLMultiArray")]
    FeatureValueNotMultiArray,

    #[error("Error from CoreML")]
    CoreMLError(CoreMLError),
}

pub struct SnowflakeEmbedModel {
    pub tokenizer: Tokenizer,
    model: Retained<MLModel>,
}

impl SnowflakeEmbedModel {
    pub fn load(path: PathBuf) -> Result<SnowflakeEmbedModel, SnowflakeEmbedModelError> {
        // Make sure the path is valid first, and is a directory ending in .mlmodelc.
        if !path.is_dir() {
            return Err(SnowflakeEmbedModelError::PathNotValid(path));
        }
        if path.extension() != Some(OsStr::new("mlmodelc")) {
            return Err(SnowflakeEmbedModelError::PathNotMLModelC(path));
        }

        // SAFETY: This follows the rough guidance of the objc2 crate for marking
        // a method as safe.
        //
        // 1. No raw pointers.
        // 2. No combinatorial arguments (i.e. variadic arguments that rely on each other).
        // 3. No known exceptions based on input.
        //    a. The url is verified to be a valid URL before passing to this method.
        let url = unsafe { NSURL::fileURLWithPath(&NSString::from_str(path.to_str().unwrap())) };

        // SAFETY: This follows the rough guidance of the objc2 crate for marking
        // a method as safe.
        //
        // 1. No raw pointers.
        // 2. No combinatorial arguments (i.e. variadic arguments that rely on each other).
        // 3. No known exceptions based on input.
        //    a. The url is verified to be a valid URL before passing to this method.
        let model = unsafe {
            MLModel::modelWithContentsOfURL_error(&url)
                .map_err(CoreMLError::from)
                .map_err(SnowflakeEmbedModelError::CoreMLError)?
        };

        // Load the model from the URL
        Ok(SnowflakeEmbedModel {
            tokenizer: Tokenizer::from_str(include_str!(
                "./tokenizers/tokenizer_arctic_embed.json"
            ))
            .map_err(SnowflakeEmbedModelError::TokenizerError)?,
            model,
        })
    }

    pub unsafe fn predict(
        &self,
        input_ids: &[u32],
        attention_mask: &[u32],
    ) -> Result<SnowflakeEmbedModelOutput, SnowflakeEmbedModelError> {
        let input = FeatureProvider::new(hashmap! {
            "input_ids" => FeatureProviderValue::MultiArrayU32(input_ids),
            "attention_mask" => FeatureProviderValue::MultiArrayU32(attention_mask),
        })
        .map_err(SnowflakeEmbedModelError::CoreMLError)?;

        // Predict the features and get the output as an MLFeatureProvider.
        let output = self
            .model
            .predictionFromFeatures_error(ProtocolObject::from_ref(&*input))
            .map_err(CoreMLError::from)
            .map_err(SnowflakeEmbedModelError::CoreMLError)?;

        // Shadow with the "last_hidden_state" feature value.
        let output = match output.featureValueForName(&NSString::from_str("last_hidden_state")) {
            Some(output) => output,
            None => {
                return Err(SnowflakeEmbedModelError::FeatureValueNotFound(
                    "last_hidden_state".to_string(),
                ))
            }
        };

        // Shadow with the MultiArray value.
        let output = MultiArray::new(
            output
                .multiArrayValue()
                .ok_or(SnowflakeEmbedModelError::FeatureValueNotMultiArray)?,
        );

        // Shadow with the underlying data.
        //
        // This is likely not the most efficient way to do this, but it's the
        // most straightforward.
        let mut embedding: Vec<f32> = vec![];
        for i in 0usize..384usize {
            embedding.push(output.get_f32(&[0, 0, i]));
        }

        Ok(SnowflakeEmbedModelOutput { embedding })
    }

    pub unsafe fn predict_with_text(
        &self,
        text: &str,
    ) -> Result<SnowflakeEmbedModelOutput, SnowflakeEmbedModelError> {
        let text_to_embed = text;
        let encoding = self
            .tokenizer
            .encode(text_to_embed, true)
            .map_err(SnowflakeEmbedModelError::TokenizerError)?;

        // If the encoding is less than token length, pad it with tokens of type 0.
        let mut ids = encoding.get_ids().to_vec();
        let mut attention_mask = encoding.get_attention_mask().to_vec();

        while ids.len() < TOKEN_LENGTH {
            ids.push(0);
        }
        while attention_mask.len() < TOKEN_LENGTH {
            attention_mask.push(0);
        }

        // Truncate the input if it's too long.
        ids.truncate(TOKEN_LENGTH);
        attention_mask.truncate(TOKEN_LENGTH);

        assert!(ids.len() == TOKEN_LENGTH);
        assert!(attention_mask.len() == TOKEN_LENGTH);

        self.predict(&ids, &attention_mask)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::cosine_similarity;

    use super::*;

    fn get_model_path() -> PathBuf {
        // Get workspace root from CARGO_WORKSPACE_DIR.
        let workspace_root = Path::new(env!("CARGO_WORKSPACE_DIR"));
        let current_file = file!();

        Path::new(workspace_root)
            .join(current_file)
            .join("../../model/SnowflakeArcticEmbed.mlmodelc")
            .canonicalize()
            .unwrap()
    }

    #[test]
    fn test_load() {
        let model = SnowflakeEmbedModel::load(get_model_path());
        assert!(model.is_ok());
    }

    // The following values are from tools/snapshot_values.py.

    const TEXT_TO_EMBED: &str =
        "Represent this sentence for searching relevant passages: Hello world!";

    #[test]
    fn test_tokens() {
        // Tests that the tokenizer is working as expected.
        let model = SnowflakeEmbedModel::load(get_model_path()).unwrap();
        let encoding = model.tokenizer.encode(TEXT_TO_EMBED, true).unwrap();

        assert_eq!(
            encoding.get_ids(),
            vec![101, 5050, 2023, 6251, 2005, 6575, 7882, 13768, 1024, 7592, 2088, 999, 102]
        );

        assert_eq!(
            encoding.get_attention_mask(),
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]
        );
    }

    #[test]
    fn test_embedding() {
        // Tests that the model is working as expected.
        let model = SnowflakeEmbedModel::load(get_model_path()).unwrap();
        let output = unsafe { model.predict_with_text(TEXT_TO_EMBED).unwrap() };

        assert_eq!(output.embedding.len(), 384);
        assert!(
            (cosine_similarity(
                &output.embedding,
                &vec![
                    -0.10022662580013275,
                    -0.24164937436580658,
                    0.02902407757937908,
                    -0.0073120673187077045,
                    -0.10384820401668549,
                    -0.1619584709405899,
                    -0.08336549252271652,
                    -0.008297640830278397,
                    -0.18513841927051544,
                    0.004393905866891146,
                    0.13586507737636566,
                    -0.1284431368112564,
                    -0.0343983955681324,
                    0.13380512595176697,
                    0.08418234437704086,
                    -0.014505929313600063,
                    0.004051485098898411,
                    0.21237850189208984,
                    -0.0495896153151989,
                    -0.057385705411434174,
                    -0.2908364534378052,
                    -0.04433506727218628,
                    0.04171959310770035,
                    0.007876080460846424,
                    0.08381622284650803,
                    -0.057293593883514404,
                    -0.010491147637367249,
                    0.1618289053440094,
                    -0.01830293983221054,
                    0.1579442322254181,
                    0.08926545083522797,
                    -0.16039814054965973,
                    -0.14341549575328827,
                    0.34278133511543274,
                    -0.1554459035396576,
                    -0.22963008284568787,
                    -0.01595240645110607,
                    -0.05790378898382187,
                    0.21414153277873993,
                    0.21988795697689056,
                    -0.009405402466654778,
                    0.09011811763048172,
                    0.09875112771987915,
                    0.24807406961917877,
                    0.08215294033288956,
                    0.11598540842533112,
                    -0.06870565563440323,
                    -0.09475518763065338,
                    0.06697194278240204,
                    0.263711154460907,
                    0.12927812337875366,
                    0.02468664012849331,
                    -0.002557676052674651,
                    0.09656698256731033,
                    -0.34793412685394287,
                    -0.13737988471984863,
                    -0.1270214468240738,
                    -0.437416672706604,
                    -0.02351461537182331,
                    0.26899269223213196,
                    -0.1231251135468483,
                    -0.06373076140880585,
                    -0.13720488548278809,
                    -0.08271678537130356,
                    -0.11643727868795395,
                    0.27349579334259033,
                    -0.27082744240760803,
                    0.3023589849472046,
                    0.06684457510709763,
                    0.08317737281322479,
                    -0.23601536452770233,
                    0.021672556176781654,
                    -0.21074925363063812,
                    -0.2931993007659912,
                    -0.2779194116592407,
                    -0.15256477892398834,
                    0.212908536195755,
                    0.0979490652680397,
                    0.16261640191078186,
                    -0.5379541516304016,
                    0.1260538101196289,
                    -0.06522055715322495,
                    -0.08500348776578903,
                    -0.2840740382671356,
                    0.07168935984373093,
                    0.012517647817730904,
                    0.0007876187446527183,
                    0.13326740264892578,
                    -0.22419005632400513,
                    0.3361026346683502,
                    0.18247093260288239,
                    -0.05600109323859215,
                    -0.13103267550468445,
                    0.21215665340423584,
                    -0.19963984191417694,
                    0.128091961145401,
                    -0.053685497492551804,
                    -0.1858239471912384,
                    0.0640791654586792,
                    0.09619937092065811,
                    -0.023236485198140144,
                    0.3873818516731262,
                    -0.06057267263531685,
                    0.16948625445365906,
                    -0.2366963028907776,
                    -0.020990729331970215,
                    -0.13848726451396942,
                    0.08806131780147552,
                    0.1416257917881012,
                    -0.30909210443496704,
                    -0.14933991432189941,
                    0.22279663383960724,
                    0.2370072454214096,
                    -0.32346463203430176,
                    0.07958388328552246,
                    0.19007420539855957,
                    -0.06210087612271309,
                    -0.09588488191366196,
                    -0.23019467294216156,
                    -0.21753360331058502,
                    0.059191156178712845,
                    -0.06945940107107162,
                    0.1476505994796753,
                    -0.20192581415176392,
                    0.05296553298830986,
                    0.04274493828415871,
                    0.20539584755897522,
                    0.08057324588298798,
                    0.20962484180927277,
                    -0.08905305713415146,
                    -0.08923182636499405,
                    -0.2848154306411743,
                    0.08487936109304428,
                    -0.01793351210653782,
                    -0.1525786966085434,
                    -0.12611114978790283,
                    -0.2478112429380417,
                    -0.09928422421216965,
                    0.12617304921150208,
                    0.41887226700782776,
                    0.2310035079717636,
                    -0.010950641706585884,
                    -0.011184356175363064,
                    0.02852417342364788,
                    0.055115144699811935,
                    0.06047238036990166,
                    0.007377361413091421,
                    0.05575132369995117,
                    -0.09072995185852051,
                    0.12065731734037399,
                    -0.3448505401611328,
                    -0.08901385217905045,
                    -0.0006560040637850761,
                    -0.32763969898223877,
                    -0.2981918156147003,
                    -0.15623268485069275,
                    -0.25119727849960327,
                    0.06872285157442093,
                    0.13390442728996277,
                    -0.00871144700795412,
                    -0.15068678557872772,
                    -0.1505182534456253,
                    1.8755474090576172,
                    0.18827427923679352,
                    -0.18226301670074463,
                    -0.015427468344569206,
                    0.174586683511734,
                    0.15862421691417694,
                    -0.241899311542511,
                    -0.048179324716329575,
                    0.14323872327804565,
                    -0.152366504073143,
                    0.25873541831970215,
                    -0.017503391951322556,
                    0.04890420660376549,
                    -0.055091314017772675,
                    0.17808797955513,
                    -0.0007466399110853672,
                    0.04654328152537346,
                    0.29466062784194946,
                    -0.10634846240282059,
                    0.2228039652109146,
                    -0.17621219158172607,
                    0.005605657119303942,
                    0.14530536532402039,
                    -0.1572730392217636,
                    -0.2425534576177597,
                    -0.3446728587150574,
                    -0.0016141640953719616,
                    0.0285215862095356,
                    0.22297628223896027,
                    0.11950432509183884,
                    0.20431813597679138,
                    0.2569465935230255,
                    0.17016451060771942,
                    -0.08069673925638199,
                    -0.14146317541599274,
                    -0.5095128417015076,
                    0.07520446926355362,
                    -0.055502474308013916,
                    -0.02008935995399952,
                    -0.008487839251756668,
                    0.0475187674164772,
                    -0.18595126271247864,
                    -0.13946683704853058,
                    0.0788164734840393,
                    0.020817644894123077,
                    -0.04393976554274559,
                    0.08706188201904297,
                    -0.1865948587656021,
                    -0.3535310626029968,
                    -0.06890549510717392,
                    0.21395649015903473,
                    -0.2577069103717804,
                    -0.24313649535179138,
                    0.1738281399011612,
                    0.1762627810239792,
                    -0.07311117649078369,
                    -0.112454354763031,
                    -0.09445194900035858,
                    0.17797259986400604,
                    0.04582560434937477,
                    0.09652157127857208,
                    -0.17035743594169617,
                    -0.17602965235710144,
                    0.1950945407152176,
                    0.19003085792064667,
                    -0.431763231754303,
                    0.14391939342021942,
                    -0.22926834225654602,
                    -0.0060722194612026215,
                    0.34729382395744324,
                    0.11469752341508865,
                    -0.3263160288333893,
                    -0.128476083278656,
                    0.030141105875372887,
                    0.1793719381093979,
                    -0.1251317858695984,
                    -0.00021663730149157345,
                    0.22022274136543274,
                    -0.3430546522140503,
                    -0.27245861291885376,
                    -0.02287066914141178,
                    -0.009697637520730495,
                    -0.12830320000648499,
                    0.25083768367767334,
                    -0.016406869515776634,
                    -0.11317128688097,
                    0.19368858635425568,
                    -0.10276948660612106,
                    -0.29210397601127625,
                    0.09197022020816803,
                    0.03814447298645973,
                    -0.07452494651079178,
                    0.19976770877838135,
                    0.0947524830698967,
                    0.14094562828540802,
                    -0.10173103213310242,
                    0.04673609137535095,
                    -0.3054170310497284,
                    -0.2166583091020584,
                    0.13359233736991882,
                    0.2841629981994629,
                    -0.33425265550613403,
                    0.1124756708741188,
                    -0.3606235384941101,
                    0.027622725814580917,
                    -0.07511387020349503,
                    0.16907179355621338,
                    0.10502281785011292,
                    0.019841890782117844,
                    -0.22581730782985687,
                    0.21650812029838562,
                    -0.41325095295906067,
                    -0.1532304286956787,
                    0.07940858602523804,
                    -0.184251070022583,
                    -0.014889700338244438,
                    -0.17701835930347443,
                    -0.07666166126728058,
                    -0.040552929043769836,
                    -0.033564243465662,
                    -0.04500817134976387,
                    0.153872549533844,
                    0.09068158268928528,
                    0.23789960145950317,
                    -0.11343415826559067,
                    0.0340830460190773,
                    0.32989928126335144,
                    0.22232823073863983,
                    -0.1381933093070984,
                    -0.058971330523490906,
                    -0.17217785120010376,
                    0.09117527306079865,
                    0.05553155019879341,
                    0.16100066900253296,
                    -0.48751378059387207,
                    -0.26049357652664185,
                    0.025846030563116074,
                    -0.011592477560043335,
                    -0.12988053262233734,
                    -0.3508143424987793,
                    -0.47648847103118896,
                    -0.286908358335495,
                    0.18072175979614258,
                    0.1267334669828415,
                    -0.034821875393390656,
                    0.03138141334056854,
                    0.21933017671108246,
                    0.07168830186128616,
                    -0.18820591270923615,
                    -0.1381378024816513,
                    0.3284159004688263,
                    -0.11387446522712708,
                    -0.33832523226737976,
                    0.12517312169075012,
                    0.10533538460731506,
                    -0.12363814562559128,
                    0.031271565705537796,
                    -0.013405432924628258,
                    -0.10546571016311646,
                    0.5594320893287659,
                    -0.16703368723392487,
                    0.08882275223731995,
                    -0.09924603253602982,
                    0.14565439522266388,
                    -0.01658201403915882,
                    0.2823231816291809,
                    0.00613423902541399,
                    -0.2820824980735779,
                    0.2962234318256378,
                    0.13923314213752747,
                    0.10816521942615509,
                    0.05631852149963379,
                    0.03715318441390991,
                    -0.030881810933351517,
                    0.0076220775954425335,
                    -0.040072351694107056,
                    -0.03385942801833153,
                    -0.33580175042152405,
                    -0.0723983570933342,
                    0.028362927958369255,
                    0.0847444087266922,
                    -0.129206582903862,
                    0.10701703280210495,
                    -0.016226496547460556,
                    -0.00013360143930185586,
                    0.13588224351406097,
                    -0.05495944619178772,
                    0.06882636249065399,
                    0.09148938208818436,
                    -0.18975959718227386,
                    -0.028921280056238174,
                    0.3721776008605957,
                    -0.21636775135993958,
                    0.11520231515169144,
                    -0.0008610209333710372,
                    -0.17439894378185272,
                    0.23069840669631958,
                    -0.2306605577468872,
                    0.013858680613338947,
                    0.028634384274482727,
                    0.17296601831912994,
                    0.11077374964952469,
                    0.35155972838401794,
                    -0.16011501848697662,
                    0.03424811735749245,
                    -0.1874975860118866,
                    0.059032633900642395,
                    0.14840175211429596,
                    -0.08384459465742111,
                    -0.05410260334610939,
                    0.32425087690353394,
                    0.2272498458623886,
                    0.20979997515678406,
                    -0.05374520644545555,
                    -0.11459589004516602,
                    -0.09411774575710297,
                    -0.007753350771963596,
                    -0.39358222484588623,
                    -0.2699919641017914,
                    0.13681617379188538,
                    -0.06282112002372742,
                    0.04523351415991783
                ]
            ) - 1.00)
                .abs()
                < 0.01
        );
    }
}
