use crate::ids::PULSE_OF_LLANOWAR;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Pulse of Llanowar: If a basic land you control is tapped for mana, it produces mana of a color of your choice instead of any other type.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PULSE_OF_LLANOWAR, "Pulse of Llanowar", "{3}{G}").with_ability(
        // Rule 106.12b: as much mana as it would have produced.
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::tapped_for_mana(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Basic)
                    .you_control(),
            ),
            instead: Instead::ProducesType {
                options: vec![
                    ManaType::White,
                    ManaType::Blue,
                    ManaType::Black,
                    ManaType::Red,
                    ManaType::Green,
                ],
                amount: None,
            },
        }),
    )
}
