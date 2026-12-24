use crate::helpers::*;
use crate::ids::GUARDIAN_ARCHON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Guardian Archon: Flying
// As this creature enters, secretly choose an opponent.
// Reveal the player you chose: You and target permanent you control each gain protection from the chosen player until end of turn. Activate only once.
pub fn card() -> CardDefinition {
    // Rule 702.16k: everything that player controls, and what they own that
    // has no controller; the player is fixed as this resolves (608.2h).
    let protection = || {
        Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).controlled_by_that_player())
    };
    CardDefinition::creature(GUARDIAN_ARCHON, "Guardian Archon", "{4}{W}{W}", &["Archon"], 5, 5)
        .with_keywords(&[Keyword::Flying])
        // With one opponent there's nothing to keep secret (the ruling).
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                // "Reveal the player you chose": only a player who chose an
                // opponent as this entered can pay that (the ruling); not
                // that opponent, controlling it now, nor anyone if it became
                // a copy on the battlefield.
                condition: Some(Condition::SamePlayer(
                    PlayerRef::ChosenPlayer,
                    PlayerRef::EachOpponent,
                )),
                once_ever: true,
                ..ActivatedAbility::new(
                    vec![],
                    vec![TargetSpec::object(ObjectFilter::permanent().you_control())],
                    Effect::ForEachPlayer {
                        players: PlayerRef::ChosenPlayer,
                        effect: Box::new(Effect::seq(vec![
                            Effect::grant_player_abilities(vec![Ability::Static(
                                StaticAbility::you_have(protection()),
                            )]),
                            Effect::gain_ability(Objects::Target(0), protection()),
                        ])),
                    },
                )
            })
            .with_text("Reveal the player you chose: You and target permanent you control each gain protection from the chosen player until end of turn. Activate only once."),
        )
}
