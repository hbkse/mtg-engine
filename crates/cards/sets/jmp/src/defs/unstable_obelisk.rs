use crate::helpers::*;
use crate::ids::UNSTABLE_OBELISK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Unstable Obelisk: {T}: Add {C}.
// {7}, {T}, Sacrifice this artifact: Destroy target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(UNSTABLE_OBELISK, "Unstable Obelisk", "{3}")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{7}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{7}, {T}, Sacrifice this artifact: Destroy target permanent."),
        )
}
