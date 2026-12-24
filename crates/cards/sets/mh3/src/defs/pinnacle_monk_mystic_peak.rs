use crate::helpers::*;
use crate::ids::PINNACLE_MONK_MYSTIC_PEAK;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Pinnacle Monk: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// When this creature enters, return target instant or sorcery card from your graveyard to your hand.
// // Mystic Peak: As this land enters, you may pay 3 life. If you don't, it enters tapped.
// {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PINNACLE_MONK_MYSTIC_PEAK,
        "Pinnacle Monk",
        "{3}{R}{R}",
        &["Djinn", "Monk"],
        2,
        2,
    )
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target instant or sorcery card from your graveyard to your hand."),
    )
    .with_modal_back_face(
        CardDefinition::land(PINNACLE_MONK_MYSTIC_PEAK, "Mystic Peak")
            .with_ability(Ability::as_enters_choose(
                EnterChoiceKind::PayLifeOrEnterTapped(3),
            ))
            .with_ability(Ability::tap_for_mana(ManaType::Red)),
    )
}
