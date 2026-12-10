all:up test down
up:;docker compose up -d server
down:;docker compose down
logs:;docker compose logs
test:;docker compose run --rm client 1> client.1 2> client.2
llama-cli:;nix run . -- cli -hf ggml-org/gemma-4-12B-it-GGUF:Q8_0 --reasoning on  --reasoning-effort max  
llama-serve:;nix run . -- serve -hf ggml-org/gemma-4-12B-it-GGUF:Q8_0 --reasoning on  --reasoning-effort max  
