use crate::helpers::*;
use crate::ids::BRACKWATER_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Brackwater Elemental: When this creature attacks or blocks, sacrifice it at the beginning of the next end step.
// Unearth {2}{U} ({2}{U}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRACKWATER_ELEMENTAL, "Brackwater Elemental", "{2}{U}", &["Elemental"], 4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_attacks(),
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: false,
                        blocked: None,
                    },
                ]),
                vec![],
                at_next_end_step(Effect::sacrifice(Objects::This)),
            )
            .with_text("When this creature attacks or blocks, sacrifice it at the beginning of the next end step."),
        )
        .with_ability(Ability::unearth("{2}{U}"))
}
