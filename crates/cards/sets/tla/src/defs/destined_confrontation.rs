use crate::ids::DESTINED_CONFRONTATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Together};

// Destined Confrontation: Each player chooses any number of creatures they control with total power 4 or less, then sacrifices all other creatures they control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        DESTINED_CONFRONTATION,
        "Destined Confrontation",
        "{2}{W}{W}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: ObjectFilter::creature().controlled_by_that_player(),
                    count: Amount::Fixed(i32::MAX),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: true,
                    together: vec![Together::TotalPowerAtMost(Amount::Fixed(4))],
                }),
            }
            .named("chosen"),
            Effect::sacrifice_by(
                Objects::Matching(ObjectFilter::creature().other_than(Objects::named("chosen"))),
                PlayerRef::EachPlayer,
            ),
        ]),
    )
}
