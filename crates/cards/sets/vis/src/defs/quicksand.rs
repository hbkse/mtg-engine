use crate::ids::QUICKSAND;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quicksand: {T}: Add {C}.
// {T}, Sacrifice this land: Target attacking creature without flying gets -1/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(QUICKSAND, "Quicksand")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::creature().attacking().without_keyword(Flying),
                )],
                Effect::pump(0, -1, -2),
            )
            .with_text("{T}, Sacrifice this land: Target attacking creature without flying gets -1/-2 until end of turn."),
        )
}
