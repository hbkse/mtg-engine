use crate::ids::ASH_ZEALOT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ash Zealot: First strike, haste
// Whenever a player casts a spell from a graveyard, this creature deals 3 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ASH_ZEALOT, "Ash Zealot", "{R}{R}", &["Human", "Warrior"], 2, 2)
        .with_keywords(&[Keyword::FirstStrike, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Any, ObjectFilter::spell().cast_from(FilterZone::Graveyard)),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(3),
                },
            )
            .with_text("Whenever a player casts a spell from a graveyard, this creature deals 3 damage to that player."),
        )
}
