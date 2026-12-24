use crate::ids::CRYSTAL_SKULL_ISU_SPYGLASS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Crystal Skull, Isu Spyglass: You may look at the top card of your library any time.
// You may play historic lands and cast historic spells from the top of your library. (Artifacts, legendaries, and Sagas are historic.)
// {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        CRYSTAL_SKULL_ISU_SPYGLASS,
        "Crystal Skull, Isu Spyglass",
        "{2}{U}{U}",
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::may_play(
        ObjectFilter::card_in_library()
            .you_control()
            .top_of_library()
            .historic(),
    )))
    .with_ability(Ability::tap_for_mana(ManaType::Blue))
}
