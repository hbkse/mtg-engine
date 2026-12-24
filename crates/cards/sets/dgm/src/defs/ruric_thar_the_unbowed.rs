use crate::helpers::*;
use crate::ids::RURIC_THAR_THE_UNBOWED;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ruric Thar, the Unbowed: Reach, vigilance
// Ruric Thar attacks each combat if able.
// Whenever a player casts a noncreature spell, Ruric Thar deals 6 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RURIC_THAR_THE_UNBOWED, "Ruric Thar, the Unbowed", "{4}{R}{G}", &["Ogre", "Warrior"], 6, 6).legendary().with_keywords(&[Keyword::Reach, Keyword::Vigilance])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Any, noncreature_spell()),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(6),
                },
            )
            .with_text("Whenever a player casts a noncreature spell, Ruric Thar deals 6 damage to that player."),
        )
}
