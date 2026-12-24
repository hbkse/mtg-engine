use crate::helpers::*;
use crate::ids::HASHEP_OASIS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Hashep Oasis: {T}: Add {C}.
// {T}, Pay 1 life: Add {G}.
// {1}{G}{G}, {T}, Sacrifice a Desert: Target creature gets +3/+3 until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(HASHEP_OASIS, "Hashep Oasis").with_subtypes(&["Desert"])
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(Ability::mana_ability(
        vec![Cost::Tap, Cost::PayLife(1)],
        Effect::add_mana(ManaType::Green),
    ))
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{1}{G}{G}"), Cost::Tap, Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Desert").you_control())],
            vec![TargetSpec::creature()],
            Effect::pump(0, 3, 3),
        )
        .with_text("{1}{G}{G}, {T}, Sacrifice a Desert: Target creature gets +3/+3 until end of turn. Activate only as a sorcery."),
    )
}
