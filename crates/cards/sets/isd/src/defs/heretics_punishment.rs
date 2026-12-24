use crate::helpers::*;
use crate::ids::HERETICS_PUNISHMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Heretic's Punishment: {3}{R}: Choose any target, then mill three cards. This enchantment deals damage to that permanent or player equal to the greatest mana value among the milled cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HERETICS_PUNISHMENT, "Heretic's Punishment", "{4}{R}").with_ability(
        Ability::activated(
            vec![mana("{3}{R}")],
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                }.named("milled"),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Aggregate {
                        over: Objects::named("milled"),
                        what: Aggregate::GreatestManaValue,
                    },
                },
            ]),
        )
        .with_text("{3}{R}: Choose any target, then mill three cards. This enchantment deals damage to that permanent or player equal to the greatest mana value among the milled cards."),
    )
}
