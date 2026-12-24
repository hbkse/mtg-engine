use crate::ids::THE_ANTIQUITIES_WAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, CharacteristicChanges, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// The Antiquities War: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Look at the top five cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// III — Artifacts you control become artifact creatures with base power and toughness 5/5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_ANTIQUITIES_WAR, "The Antiquities War", "{3}{U}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(5),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("I, II — Look at the top five cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::Continuous {
                    what: Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control(),
                    ),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        set_base_pt: Some((5, 5)),
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("III — Artifacts you control become artifact creatures with base power and toughness 5/5 until end of turn."),
        )
}
