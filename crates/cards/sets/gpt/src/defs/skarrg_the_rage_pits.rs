use crate::helpers::*;
use crate::ids::SKARRG_THE_RAGE_PITS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Skarrg, the Rage Pits: {T}: Add {C}.
// {R}{G}, {T}: Target creature gets +1/+1 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(SKARRG_THE_RAGE_PITS, "Skarrg, the Rage Pits")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{R}{G}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::pump(0, 1, 1),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                ]),
            )
            .with_text(
                "{R}{G}, {T}: Target creature gets +1/+1 and gains trample until end of turn.",
            ),
        )
}
