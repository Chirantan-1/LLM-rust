Completed step 1 of building an llm from scratch

1. Byte pair encoding
   - implemented bpe in rust, I've included a list of steps to implement it with some rough code in /bpe/bpe.txt.
   - Generated two sets of tokens of size 32768 and 65536 included in releases tab.
   - Training code: **/bpe/bin/train.rs**.
   - Example of encryption and decryption using the generated .bin: **/bpe/bin/end.rs**.
   - Example use command ```cargo run --bin end "/home/chir123/bpe/input.txt" "/home/chir123/bpe/65536.bin"```
   - Trained on text from wikipedia. (text file & words.json: **https://huggingface.co/datasets/cher-123/Wiki**).
   - Bonus:- I'd tried an implementation of a Bi-index map, I didnt use it in my final version but I've included it in **/bpe/BiInd_test.txt**.

*Will continue with more steps*
