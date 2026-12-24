use crate::helpers::*;
use crate::ids::HIEROPHANTS_CHALICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Hierophant's Chalice: When this artifact enters, target opponent loses 1 life and you gain 1 life.
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HIEROPHANTS_CHALICE, "Hierophant's Chalice", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)]),
            )
            .with_text(
                "When this artifact enters, target opponent loses 1 life and you gain 1 life.",
            ),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
}
