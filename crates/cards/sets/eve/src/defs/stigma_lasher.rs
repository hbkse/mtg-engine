use crate::ids::STIGMA_LASHER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Stigma Lasher: Wither (This deals damage to creatures in the form of -1/-1 counters.)
// Whenever this creature deals damage to a player, that player can't gain life for the rest of the game.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STIGMA_LASHER,
        "Stigma Lasher",
        "{R}{R}",
        &["Elemental", "Shaman"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Wither])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            // Rules 119.7 / 611.2a.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::TheRestOfTheGame,
                effect: Box::new(Effect::player_gets(
                    PlayerRef::Triggering,
                    StaticAbility::cant_gain_life(Who::You),
                )),
            },
        )
        .with_text("Whenever this creature deals damage to a player, that player can't gain life for the rest of the game."),
    )
}
