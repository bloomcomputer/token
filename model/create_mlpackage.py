from collections import OrderedDict

from transformers import AutoTokenizer, AutoModel
from coremltools import ComputeUnit

from exporters.coreml import export, validate_model_outputs
from exporters.coreml.models import BertCoreMLConfig
from exporters.coreml.config import InputDescription
from exporters.utils import logging

import sys

logger = logging.get_logger("exporters.coreml")
logger.setLevel(logging.INFO)

class MyCoreMLConfig(BertCoreMLConfig):
    @property
    def inputs(self) -> OrderedDict[str, InputDescription]:
        input_descs = super().inputs
        input_descs["input_ids"].sequence_length = 384
        return input_descs

# The model checkpoint is passed as first argument.
model_ckpt = sys.argv[1]

preprocessor = AutoTokenizer.from_pretrained(model_ckpt)
base_model = AutoModel.from_pretrained(model_ckpt, torchscript=True)

config = MyCoreMLConfig(base_model.config, "feature-extraction")

mlmodel = export(preprocessor, base_model, config)
mlmodel.save("Model.mlpackage")

validate_model_outputs(
    config, preprocessor, base_model, mlmodel, config.atol_for_validation
)