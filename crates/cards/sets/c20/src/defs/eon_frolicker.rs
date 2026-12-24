use crate::ids::EON_FROLICKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Eon Frolicker: Flying
// When this creature enters, if you cast it, target opponent takes an extra turn after this one. Until your next turn, you and planeswalkers you control gain protection from that player. (You and planeswalkers you control can't be targeted, dealt damage, or enchanted by anything controlled by that player.)
pub fn card() -> CardDefinition {
    // Rule 702.16k: from each object that player controls, or owns if it has
    // no controller, the player being fixed as this resolves.
    let from_that_player = || {
        Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).controlled_by_that_player())
    };
    CardDefinition::creature(EON_FROLICKER, "Eon Frolicker", "{2}{U}{U}", &["Elemental", "Otter"], 5, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::WasCast,
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::ExtraTurn {
                        player: PlayerRef::Target(0),
                        rules: vec![],
                    },
                    Effect::ForEachPlayer {
                        players: PlayerRef::Target(0),
                        effect: Box::new(Effect::UntilYourNextTurn(Box::new(Effect::seq(vec![
                            Effect::grant_player_abilities(vec![Ability::Static(
                                StaticAbility::you_have(from_that_player()),
                            )]),
                            // Rule 611.2c: those you control as this resolves.
                            Effect::gain_ability(
                                Objects::Matching(
                                    ObjectFilter::permanent()
                                        .with_type(CardType::Planeswalker)
                                        .you_control(),
                                ),
                                from_that_player(),
                            ),
                        ])))),
                    },
                ]),
            )
            .with_text("When this creature enters, if you cast it, target opponent takes an extra turn after this one. Until your next turn, you and planeswalkers you control gain protection from that player. (You and planeswalkers you control can't be targeted, dealt damage, or enchanted by anything controlled by that player.)"),
        )
}
