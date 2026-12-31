step "NuGet: pack native libraries and replay from the local package"
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fortranio-capi
bash csharp/pack.sh
