use crate::helpers::*;
use crate::ids::SOARING_LIGHTBRINGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Soaring Lightbringer: Flying. Other enchantment creatures you control have flying. Whenever you attack a player, create a 1/1 white Glimmer enchantment creature token that's tapped and attacking that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOARING_LIGHTBRINGER,
        "Soaring Lightbringer",
        "{4}{W}",
        &["Bird", "Glimmer"],
        4,
        5,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Flying])
    .with_ability(Ability::grant(
        // "Enchantment creatures": a second type predicate (`with_type`
        // would widen the list to "creature or enchantment").
        ObjectFilter::creature()
            .with(Predicate::Type(vec![CardType::Enchantment]))
            .you_control()
            .other(),
        Flying,
    ))
    .with_ability(
        // Rule 508.3e: once for each player attacked.
        Ability::triggered(
            Trigger::AttacksPlayer {
                attacker: Who::You,
                defender: Who::Any,
            },
            vec![],
            Effect::seq(vec![
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(
                        token("dsc", token_ids::GLIMMER),
                    ),
                    count: 1.into(),
                    tapped: true,
                    counters: vec![],
                    attached_to: None,
                }.named("created"),
                // Rule 508.4: attacking the player the effect names.
                Effect::PutIntoCombatAttackingPlayer {
                    what: Objects::named("created"),
                    player: PlayerRef::Triggering,
                },
            ]),
        )
        .with_text("Whenever you attack a player, create a 1/1 white Glimmer enchantment creature token that's tapped and attacking that player."),
    )
}
