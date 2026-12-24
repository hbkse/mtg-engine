use crate::helpers::*;
use crate::ids::KESSIG_MALCONTENTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kessig Malcontents: When this creature enters, it deals damage to target player or planeswalker equal to the number of Humans you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KESSIG_MALCONTENTS, "Kessig Malcontents", "{2}{R}", &["Human", "Warrior"], 3, 1).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player_or_planeswalker()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::permanent().you_control().subtype("Human")),
            },
        )
        .with_text("When this creature enters, it deals damage to target player or planeswalker equal to the number of Humans you control."),
    )
}
