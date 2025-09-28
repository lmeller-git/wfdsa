pub(crate) struct StaticBTree<B: Buffer> {
    node_pool: B,
}

impl<B: Buffer> StaticBTree<B> {
    pub(crate) fn new(depth: usize) -> Self {
        // let mut root = AllocNode::new();
        // root.add_all_children(depth);

        // Self { root }
        todo!()
    }
}

pub(crate) trait Buffer {}

pub(crate) struct StackBuf<const N: usize, T> {
    inner: [T; N],
}

pub(crate) struct UnsafeBuf<T> {
    ptr: *const T,
    len: usize,
}

#[cfg(feature = "alloc")]
mod alloc_ {
    use alloc::boxed::Box;

    pub(crate) struct HeapBuf<T> {
        inner: Box<[T]>,
    }
}
