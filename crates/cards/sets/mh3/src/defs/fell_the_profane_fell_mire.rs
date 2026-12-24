use crate::ids::FELL_THE_PROFANE_FELL_MIRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Fell the Profane: Destroy target creature or planeswalker.
// // Fell Mire: As this land enters, you may pay 3 life. If you don't, it enters tapped.
// {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FELL_THE_PROFANE_FELL_MIRE, "Fell the Profane", "{2}{B}{B}")
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_modal_back_face(
            CardDefinition::land(FELL_THE_PROFANE_FELL_MIRE, "Fell Mire")
                .with_ability(Ability::as_enters_choose(
                    EnterChoiceKind::PayLifeOrEnterTapped(3),
                ))
                .with_ability(Ability::tap_for_mana(ManaType::Black)),
        )
}
