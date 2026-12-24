use crate::helpers::*;
use crate::ids::BOROS_RECKONER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Boros Reckoner: Whenever this creature is dealt damage, it deals that much damage to any target.
// {R/W}: This creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOROS_RECKONER,
        "Boros Reckoner",
        "{R/W}{R/W}{R/W}",
        &["Minotaur", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![TargetSpec::any_target()],
            // Rule 608.2h: as it last existed if it has left the battlefield.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text(
            "Whenever this creature is dealt damage, it deals that much damage to any target.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R/W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("{R/W}: This creature gains first strike until end of turn."),
    )
}
