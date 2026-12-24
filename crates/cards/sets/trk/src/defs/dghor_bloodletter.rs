use crate::ids::DGHOR_BLOODLETTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// D'Ghor Bloodletter: When this creature enters, choose one —
// • All other creatures get -1/-1 until end of turn.
// • Each player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DGHOR_BLOODLETTER,
        "D'Ghor Bloodletter",
        "{2}{B}",
        &["Klingon", "Assassin"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![],
                    Effect::Pump {
                        what: Objects::Matching(ObjectFilter::creature().other()),
                        power: Amount::Fixed(-1),
                        toughness: Amount::Fixed(-1),
                    },
                ),
                (
                    vec![],
                    Effect::PlayerSacrifices {
                        player: PlayerRef::EachPlayer,
                        filter: ObjectFilter::creature(),
                        count: Amount::Fixed(1),
                    },
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• All other creatures get -1/-1 until end of turn.\n• Each player sacrifices a creature of their choice."),
    )
}
