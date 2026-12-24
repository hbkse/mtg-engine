use crate::ids::DEBT_TO_THE_KAMI;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Debt to the Kami: Choose one —
// • Target opponent exiles a creature they control.
// • Target opponent exiles an enchantment they control.
pub fn card() -> CardDefinition {
    let mode = |filter: ObjectFilter| {
        (
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::choose_objects(PlayerRef::Target(0), filter.controlled_by_target(0), 1)
                    .named("chosen"),
                Effect::exile(Objects::named("chosen")),
            ]),
        )
    };
    CardDefinition::instant(DEBT_TO_THE_KAMI, "Debt to the Kami", "{2}{B}").modal(vec![
        mode(ObjectFilter::creature()),
        mode(ObjectFilter::permanent().with_type(CardType::Enchantment)),
    ])
}
