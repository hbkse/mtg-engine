use crate::helpers::*;
use crate::ids::ROSHAN_HIDDEN_MAGISTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Roshan, Hidden Magister: Other creatures you control are Assassins in addition to their other types. The same is true for creature spells you control and creature cards you own that aren't on the battlefield.
// Face-down creatures you control have menace.
// Whenever a permanent you control is turned face up, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    // Rules 205.3m, 613.1d: one static per place the objects can be.
    let are_assassins = |filter: ObjectFilter| {
        Ability::Static(StaticAbility::SetCharacteristics {
            filter,
            changes: CharacteristicChanges {
                add_subtypes: vec!["Assassin".to_string()],
                ..Default::default()
            },
        })
    };
    CardDefinition::creature(ROSHAN_HIDDEN_MAGISTER, "Roshan, Hidden Magister", "{3}{B}", &["Human", "Assassin"], 4, 4)
        .legendary()
        .with_ability(are_assassins(creatures_you_control().other()))
        .with_ability(are_assassins(
            ObjectFilter::spell()
                .with_type(CardType::Creature)
                .you_control(),
        ))
        // Rule 108.2: a spell on the stack cast from a card you own is a
        // creature card you own that isn't on the battlefield, whoever
        // controls it.
        .with_ability(are_assassins(
            ObjectFilter::spell()
                .with_type(CardType::Creature)
                .you_own()
                .represented_by_card(),
        ))
        .with_ability(are_assassins(
            ObjectFilter::card_in_hand()
                .with_type(CardType::Creature)
                .you_own(),
        ))
        .with_ability(are_assassins(
            ObjectFilter::card_in_library()
                .with_type(CardType::Creature)
                .you_own(),
        ))
        .with_ability(are_assassins(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .you_own(),
        ))
        .with_ability(are_assassins(
            ObjectFilter::card_in_exile()
                .with_type(CardType::Creature)
                .you_own(),
        ))
        .with_ability(Ability::grant(
            creatures_you_control().face_down(true),
            Keyword::Menace,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::TurnedFaceUp)
                        .object(ObjectFilter::permanent().you_control()),
                ),
                vec![],
                Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
            )
            .with_text("Whenever a permanent you control is turned face up, you draw a card and you lose 1 life."),
        )
}
