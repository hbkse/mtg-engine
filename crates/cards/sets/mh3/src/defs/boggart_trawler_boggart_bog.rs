use crate::ids::BOGGART_TRAWLER_BOGGART_BOG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Boggart Trawler: When this creature enters, exile target player's graveyard.
// // Boggart Bog: As this land enters, you may pay 3 life. If you don't, it enters tapped.
// {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOGGART_TRAWLER_BOGGART_BOG,
        "Boggart Trawler",
        "{2}{B}",
        &["Goblin"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0)),
            )),
        )
        .with_text("When this creature enters, exile target player's graveyard."),
    )
    .with_modal_back_face(
        CardDefinition::land(BOGGART_TRAWLER_BOGGART_BOG, "Boggart Bog")
            .with_ability(Ability::as_enters_choose(
                EnterChoiceKind::PayLifeOrEnterTapped(3),
            ))
            .with_ability(Ability::tap_for_mana(ManaType::Black)),
    )
}
