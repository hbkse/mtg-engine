use crate::helpers::*;
use crate::ids::WITCHS_CLINIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Witch's Clinic: {T}: Add {C}.
// {2}, {T}: Target commander gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(WITCHS_CLINIC, "Witch's Clinic")
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Fixed(vec![
            ManaType::Colorless,
        ]))))
        // Rule 903.3: only a Commander game has commanders to target.
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::permanent().commander())],
                Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
            )
            .with_text("{2}, {T}: Target commander gains lifelink until end of turn."),
        )
}
