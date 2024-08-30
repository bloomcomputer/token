#!/usr/bin/env bash

# This is a HuggingFace model name.
MODEL_NAME=Snowflake/snowflake-arctic-embed-s
OUTPUT_NAME=SnowflakeArcticEmbed

# If python3.10 is not installed, install it.
if ! command -v python3.10 &> /dev/null
then
    brew install python@3.10
    pip3.10 install torch==2.2.0 "numpy<2"
fi

# If the exporters repo is not cloned, clone it.
if [ ! -d "exporters" ]
then
    git clone git@github.com:huggingface/exporters.git
fi

cd exporters
pip3.10 install -e .
cd ../

rm -rf $OUTPUT_NAME.mlpackage $OUTPUT_NAME.mlmodelc $OUTPUT_NAME.m $OUTPUT_NAME.h

python3.10 create_mlpackage.py "$MODEL_NAME"

mv Model.mlpackage $OUTPUT_NAME.mlpackage
xcrun coremlcompiler compile $OUTPUT_NAME.mlpackage .
xcrun coremlcompiler generate $OUTPUT_NAME.mlpackage .
