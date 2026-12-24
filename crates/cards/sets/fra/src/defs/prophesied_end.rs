use crate::ids::PROPHESIED_END;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Prophesied End: Destroy target creature. If it wasn't attacking, its controller draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PROPHESIED_END, "Prophesied End", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().attacking(),
            },
            Effect::Destroy(Objects::Target(0)),
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::DrawCards {
                    player: PlayerRef::ControllerOfTarget(0),
                    count: Amount::Fixed(1),
                },
            ]),
        ),
    )
}
