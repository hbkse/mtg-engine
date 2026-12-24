use crate::helpers::*;
use crate::ids::SHEOLDREDS_RESTORATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Sheoldred's Restoration: Kicker {2}{W} (You may pay an additional {2}{W} as you cast this spell.)
// Return target creature card from your graveyard to the battlefield. If this spell was kicked, you gain life equal to that card's mana value. Otherwise, you lose that much life.
// Exile Sheoldred's Restoration.
pub fn card() -> CardDefinition {
    let mana_value = || Amount::Quantity {
        of: Objects::named("entered"),
        what: Quantity::CardManaValue,
    };
    CardDefinition::sorcery(SHEOLDREDS_RESTORATION, "Sheoldred's Restoration", "{3}{B}")
        .with_ability(Ability::kicker("{2}{W}"))
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }
                .named("entered"),
                Effect::if_else(
                    Condition::Kicked,
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: mana_value(),
                    },
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: mana_value(),
                    },
                ),
                Effect::exile(Objects::This),
            ]),
        )
}
