use crate::helpers::*;
use crate::ids::STARDEW_VALLEY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Stardew Valley: {T}: Add {C}.
// {2}, {T}, Tap an untapped creature you control: Create a Food token.
// {3}, {T}: Choose target permanent you control. Draw a card, then another player of your choice may gain control of that permanent. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(STARDEW_VALLEY, "Stardew Valley")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::tap_matching(creatures_you_control().tapped(false), 1),
                ],
                vec![],
                create_food(),
            )
            .with_text("{2}, {T}, Tap an untapped creature you control: Create a Food token."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::permanent().you_control())],
                Effect::seq(vec![
                    Effect::draw(1),
                    // The other player decides (608.2d); there's only one.
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(Effect::Optional {
                            effect: Box::new(Effect::GainControl {
                                what: Objects::Target(0),
                                player: PlayerRef::ThatPlayer,
                                until_end_of_turn: false,
                            }),
                        }),
                    },
                ]),
            )
            .with_text("{3}, {T}: Choose target permanent you control. Draw a card, then another player of your choice may gain control of that permanent. Activate only as a sorcery."),
        )
}
