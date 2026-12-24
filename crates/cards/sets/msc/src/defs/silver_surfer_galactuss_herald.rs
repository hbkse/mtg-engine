use crate::helpers::*;
use crate::ids::SILVER_SURFER_GALACTUSS_HERALD;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Silver Surfer, Galactus's Herald: Flying
// When Silver Surfer enters, you may search your library for a card named Galactus, Devourer of Worlds, reveal it, put it into your hand, then shuffle.
// Whenever Silver Surfer deals combat damage to a player, until the end of your next turn, target creature attacks that player each combat if able.
pub fn card() -> CardDefinition {
    // Rule 508.1d: one requirement, obeyed only by attacking that player
    // (none when it can't attack them).
    let attacks = |who: Who| {
        Effect::UntilEndOfYourNextTurn(Box::new(Effect::restrict(
            Objects::Target(0),
            Restriction::AttacksPlayerIfAble(who),
        )))
    };
    CardDefinition::creature(
        SILVER_SURFER_GALACTUSS_HERALD,
        "Silver Surfer, Galactus's Herald",
        "{5}",
        &["Alien", "Hero"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(may_search_for_named("Galactus, Devourer of Worlds"))
            .with_text("When Silver Surfer enters, you may search your library for a card named Galactus, Devourer of Worlds, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::creature()],
            // "That player" is the player dealt the damage: an opponent, or
            // you if the damage was redirected to you.
            Effect::if_else(
                Condition::SamePlayer(PlayerRef::Triggering, PlayerRef::Controller),
                attacks(Who::You),
                attacks(Who::Opponent),
            ),
        )
        .with_text("Whenever Silver Surfer deals combat damage to a player, until the end of your next turn, target creature attacks that player each combat if able."),
    )
}
