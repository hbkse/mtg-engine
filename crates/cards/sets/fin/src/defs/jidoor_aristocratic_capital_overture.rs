use crate::helpers::*;
use crate::ids::JIDOOR_ARISTOCRATIC_CAPITAL_OVERTURE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Jidoor, Aristocratic Capital: This land enters tapped.
// {T}: Add {U}.
// // Overture: Target opponent mills half their library, rounded down. (Then exile this card. You may play the land later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::land(
        JIDOOR_ARISTOCRATIC_CAPITAL_OVERTURE,
        "Jidoor, Aristocratic Capital",
    )
    .with_subtypes(&["Town"])
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::tap_for_mana(ManaType::Blue))
    .with_adventure(
        CardDefinition::sorcery(
            JIDOOR_ARISTOCRATIC_CAPITAL_OVERTURE,
            "Overture",
            "{4}{U}{U}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![TargetSpec::opponent()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Half {
                    of: Box::new(count(
                        ObjectFilter::in_zone(FilterZone::Library)
                            .owned_by(ControllerFilter::TargetPlayer(0)),
                    )),
                    round_up: false,
                },
            },
        ),
    )
}
