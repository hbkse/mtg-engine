use crate::ids::ORACLE_OF_MUL_DAYA;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Oracle of Mul Daya: You may play an additional land on each of your turns.
// Play with the top card of your library revealed.
// You may play lands from the top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORACLE_OF_MUL_DAYA,
        "Oracle of Mul Daya",
        "{3}{G}",
        &["Elf", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::AdditionalLand))
    .with_ability(Ability::Static(StaticAbility::PlayWithTopCardRevealed))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .with_type(CardType::Land)
            .top_of_library(),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
