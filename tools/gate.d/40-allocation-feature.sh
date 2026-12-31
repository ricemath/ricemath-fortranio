step "Allocation feature: explicit no_std feature builds"
for allocation_features in "" "alloc" "std" "datcom"; do
    nice -n 10 cargo check --offline --locked -j 2 --lib --no-default-features --features "$allocation_features"
done
# Keep the allocating no_std build covered as well as the feature-free target build.
nice -n 10 cargo build --offline --locked -j 2 --lib --no-default-features --features alloc --target thumbv7em-none-eabihf
