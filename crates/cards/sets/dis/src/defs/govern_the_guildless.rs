use crate::helpers::*;
use crate::ids::GOVERN_THE_GUILDLESS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Govern the Guildless: Gain control of target monocolored creature.
// Forecast — {1}{U}, Reveal this card from your hand: Target creature becomes the color or colors of your choice until end of turn. (Activate only during your upkeep and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GOVERN_THE_GUILDLESS, "Govern the Guildless", "{5}{U}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().monocolored())],
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
        .with_ability(Ability::forecast(
            vec![mana("{1}{U}")],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::ChooseColors,
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_chosen_color: true,
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            ]),
            "Forecast — {1}{U}, Reveal this card from your hand: Target creature becomes the color or colors of your choice until end of turn. (Activate only during your upkeep and only once each turn.)",
        ))
}
