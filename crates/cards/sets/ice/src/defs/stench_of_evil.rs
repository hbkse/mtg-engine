use crate::helpers::ice_age::unless_pays;
use crate::ids::STENCH_OF_EVIL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Stench of Evil: Destroy all Plains. For each land destroyed this way, Stench of Evil deals 1 damage to that land's controller unless they pay {2}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STENCH_OF_EVIL, "Stench of Evil", "{2}{B}{B}").spell(
        // Rule 608.2h: each land's controller as it was destroyed.
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().subtype("Plains"),
            ))
            .named("destroyed"),
            Effect::ForEachObject {
                what: Objects::named("destroyed"),
                effect: Box::new(unless_pays(
                    PlayerRef::ItsController,
                    "{2}",
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::ItsController),
                        amount: Amount::Fixed(1),
                    },
                )),
            },
        ]),
    )
}
