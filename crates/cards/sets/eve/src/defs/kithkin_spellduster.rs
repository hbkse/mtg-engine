use crate::helpers::*;
use crate::ids::KITHKIN_SPELLDUSTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kithkin Spellduster: Flying
// {1}{W}, Sacrifice this creature: Destroy target enchantment.
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITHKIN_SPELLDUSTER,
        "Kithkin Spellduster",
        "{4}{W}",
        &["Kithkin", "Wizard"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{1}{W}, Sacrifice this creature: Destroy target enchantment."),
    )
    .with_ability(Ability::persist())
}
