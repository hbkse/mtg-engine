use crate::ids::MYR_MOONVESSEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Myr Moonvessel: When this creature dies, add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYR_MOONVESSEL, "Myr Moonvessel", "{1}", &["Myr"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_dies(Effect::add_mana(ManaType::Colorless))
                .with_text("When this creature dies, add {C}."),
        )
}
