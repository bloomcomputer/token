import torch
from transformers import AutoModel, AutoTokenizer
import json

tokenizer = AutoTokenizer.from_pretrained('Snowflake/snowflake-arctic-embed-s')
model = AutoModel.from_pretrained('Snowflake/snowflake-arctic-embed-s', add_pooling_layer=False)
model.eval()

query_tokens = tokenizer(["Represent this sentence for searching relevant passages: Hello world!"], padding=True, truncation=True, return_tensors='pt', max_length=512)

# Compute token embeddings
with torch.no_grad():
    query_embeddings = model(**query_tokens)[0][:, 0]

print (query_tokens['input_ids'])
print (query_tokens['attention_mask'])

print (json.dumps(query_embeddings.numpy().tolist()))

# normalize embeddings
query_embeddings = torch.nn.functional.normalize(query_embeddings, p=2, dim=1)

print (json.dumps(query_embeddings.numpy().tolist()))
