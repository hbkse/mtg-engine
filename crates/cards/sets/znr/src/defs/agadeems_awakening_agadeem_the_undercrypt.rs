use crate::ids::AGADEEMS_AWAKENING_AGADEEM_THE_UNDERCRYPT;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec, Together};

// Agadeem's Awakening: Return from your graveyard to the battlefield any number of target creature cards that each have a different mana value X or less.
// // Agadeem, the Undercrypt: As this land enters, you may pay 3 life. If you don't, it enters tapped.
// {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        AGADEEMS_AWAKENING_AGADEEM_THE_UNDERCRYPT,
        "Agadeem's Awakening",
        "{X}{B}{B}{B}",
    )
    .spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Creature)
                    .max_mana_value_amount(Amount::X),
            )
            .any_number()
            .together(Together::DifferentManaValues),
        ],
        Effect::PutOntoBattlefield {
            what: Objects::EachTarget,
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
    .with_modal_back_face(
        CardDefinition::land(
            AGADEEMS_AWAKENING_AGADEEM_THE_UNDERCRYPT,
            "Agadeem, the Undercrypt",
        )
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::PayLifeOrEnterTapped(3),
        ))
        .with_ability(Ability::tap_for_mana(ManaType::Black)),
    )
}
