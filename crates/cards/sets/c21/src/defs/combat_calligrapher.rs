use crate::helpers::*;
use crate::ids::COMBAT_CALLIGRAPHER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Combat Calligrapher: Flying
// Inklings can't attack you or planeswalkers you control.
// Whenever a player attacks one of your opponents, that attacking player creates a tapped 2/1 white and black Inkling creature token with flying that's attacking that opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COMBAT_CALLIGRAPHER, "Combat Calligrapher", "{3}{W}", &["Bird", "Cleric"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::permanent().subtype("Inkling"),
            restriction: Restriction::cant_attack_player_or_planeswalkers(Who::You),
        }))
        .with_ability(
            // Rule 508.3e: once for each opponent attacked; you're a player
            // too, so your own attacks count.
            Ability::triggered(
                Trigger::AttacksPlayer {
                    attacker: Who::Any,
                    defender: Who::Opponent,
                },
                vec![],
                Effect::seq(vec![
                    // Rule 508.1: the attacking player is the active player.
                    Effect::create_tokens_for(
                        PlayerRef::ActivePlayer,
                        token("stx", token_ids::INKLING_2_1_WHITE_BLACK),
                        Amount::Fixed(1),
                    )
                    .tokens_tapped()
                    .named("created"),
                    // Rule 508.4: attacking the player the effect names.
                    Effect::PutIntoCombatAttackingPlayer {
                        what: Objects::named("created"),
                        player: PlayerRef::Triggering,
                    },
                ]),
            )
            .with_text("Whenever a player attacks one of your opponents, that attacking player creates a tapped 2/1 white and black Inkling creature token with flying that's attacking that opponent."),
        )
}
