use crate::ids::AKKI_LAVARUNNER_TOK_TOK_VOLCANO_BORN;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Akki Lavarunner: Haste
// Whenever this creature deals damage to an opponent, flip it.
// // Tok-Tok, Volcano Born: Protection from red
// If a red source would deal damage to a player, it deals that much damage plus 1 to that player instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKKI_LAVARUNNER_TOK_TOK_VOLCANO_BORN,
        "Akki Lavarunner",
        "{3}{R}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::Flip(Objects::This),
        )
        .with_text("Whenever this creature deals damage to an opponent, flip it."),
    )
    .flips_into(
        CardDefinition::creature(
            AKKI_LAVARUNNER_TOK_TOK_VOLCANO_BORN,
            "Tok-Tok, Volcano Born",
            "",
            &["Goblin", "Shaman"],
            2,
            2,
        )
        .legendary()
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
        ))
        // Rule 614.1a: whoever controls the source or is dealt damage.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                to: None,
                source: ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
                opponents_only: false,
                to_player: Some(Who::Any),
                combat: None,
            },
            instead: Instead::plus(1),
        })),
    )
}
