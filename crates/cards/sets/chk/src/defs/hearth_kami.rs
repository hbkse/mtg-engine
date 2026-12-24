use crate::helpers::*;
use crate::ids::HEARTH_KAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Hearth Kami: {X}, Sacrifice this creature: Destroy target artifact with mana value X.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEARTH_KAMI, "Hearth Kami", "{1}{R}", &["Spirit"], 2, 1).with_ability(
        Ability::activated(
            vec![mana("{X}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .mana_value_amount(Amount::X),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{X}, Sacrifice this creature: Destroy target artifact with mana value X."),
    )
}
