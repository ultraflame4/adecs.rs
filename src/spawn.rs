use crate::{component::ComponentInstance, static_components::StaticComponent};

pub trait Spawnable {
    fn into_instance(self) -> ComponentInstance;
}

impl<S: StaticComponent> Spawnable for S {
    fn into_instance(self) -> ComponentInstance {
        self.into()
    }
}
impl Spawnable for ComponentInstance {
    fn into_instance(self) -> ComponentInstance {
        self
    }
}

macro_rules! impl_spawn_bundle {
    () => {};
    ($first:ident, $($seq: ident),* $(,)?) => {
        impl_spawn_bundle!( $($seq,)*);
        impl<$first : Spawnable, $($seq : Spawnable),*> crate::world::SpawnBundle for ($first, $($seq),*) {
            fn into(self) -> Vec<ComponentInstance> {
                #[allow(non_snake_case)]
                let ($first, $( $seq ,)*) = self;
                vec![
                    $first.into_instance(),  $($seq.into_instance() ),*
                ]
            }
        }

    };
}

impl_spawn_bundle!(T0, T1, T2, T3, T4, T5, T6, T7, T8, T9);
