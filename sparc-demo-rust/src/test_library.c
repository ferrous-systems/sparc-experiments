// test library
//
// C functions to be called from Rust to check ABI correctness

#include <stdint.h>
#include <stdarg.h>

/// Testing the fix in https://github.com/rust-lang/rust/pull/160401
struct TwoU8s {
    uint8_t one;
    uint8_t two;
};

struct TwoU8s rust_dbg_extern_return_TwoU8s() {
    struct TwoU8s s;
    s.one = 10;
    s.two = 20;
    return s;
}

struct TwoU8s rust_dbg_extern_identity_TwoU8s(struct TwoU8s u) {
    return u;
}

/**
Describes the functions that [rust_dbg_use_vargs] will take
*/
typedef unsigned int varg_fn_t(unsigned int count, ...);


/**
Pass this function a count, and then that many `unsigned int` values as arguments.

Returns their sum.
*/
unsigned int rust_dbg_varg_test(unsigned int count, ...) {
    va_list args; 
    va_start(args, count);
    unsigned int total = 0;
    for(unsigned int i = 0; i < count; i++) {
        unsigned int num = va_arg(args, unsigned int);
        total += num;
    }
    return total;
}

/**
Takes a variadic function and calls it
*/
unsigned int rust_dbg_use_vargs(varg_fn_t fn) {
    return fn(3, 1000, 2000, 3000);
}
