use crate::ids::MAARIKA_BRUTAL_GLADIATOR;
use mtg_engine_core::ability::{
    Ability, DamageRecipient, Keyword, Restriction, StaticAbility, Trigger,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Maarika, Brutal Gladiator: Maarika, Brutal Gladiator must be blocked if able.
// As long as it's your turn, Maarika has indestructible.
// Whenever Maarika deals damage to a creature, if that creature was dealt excess damage this turn, that creature's controller sacrifices a noncreature, nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAARIKA_BRUTAL_GLADIATOR,
        "Maarika, Brutal Gladiator",
        "{2}{B}{R}{G}",
        &["Human", "Warrior"],
        7,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::must_be_blocked_if_able(),
    }))
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
        },
    ))
    .with_ability(
        Ability::triggered_if(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Creature,
            ),
            // Rule 120.10: excess damage this turn, from all sources.
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::creature().excess_damage_this_turn(),
            },
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::ControllerOf(That::Triggering),
                filter: ObjectFilter::permanent()
                    .not_type(CardType::Creature)
                    .not_type(CardType::Land),
                count: mtg_engine_core::effect::Amount::Fixed(1),
            },
        )
        .with_text("Whenever Maarika deals damage to a creature, if that creature was dealt excess damage this turn, that creature's controller sacrifices a noncreature, nonland permanent."),
    )
}
