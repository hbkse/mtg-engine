use crate::ids::BOJUKA_BOG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Bojuka Bog: This land enters tapped.
// When this land enters, exile target player's graveyard.
// {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(BOJUKA_BOG, "Bojuka Bog")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0)),
                )),
            )
            .with_text("When this land enters, exile target player's graveyard."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Black))
}
