use crate::ids::PALE_MOON;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Pale Moon: Until end of turn, if a player taps a nonbasic land for mana, it produces colorless mana instead of any other type.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PALE_MOON, "Pale Moon", "{1}{U}").spell(
        vec![],
        // Rule 106.12b.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::tapped_for_mana(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic),
            ),
            instead: Instead::ProducesType {
                options: vec![ManaType::Colorless],
                amount: None,
            },
        })]),
    )
}
