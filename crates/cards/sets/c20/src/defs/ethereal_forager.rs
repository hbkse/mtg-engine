use crate::ids::ETHEREAL_FORAGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ethereal Forager: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Flying
// Whenever this creature attacks, you may return an instant or sorcery card exiled with this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ETHEREAL_FORAGER, "Ethereal Forager", "{4}{U}{U}", &["Elemental", "Whale"], 3, 3)
        .with_keywords(&[Keyword::Delve, Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                // Rules 702.66a / 607.2: the cards its delve exiled, chosen
                // as this resolves.
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            ObjectFilter::exiled_with_delve()
                                .any_type(&[CardType::Instant, CardType::Sorcery]),
                            1,
                        )
                        .named("chosen"),
                        Effect::ReturnToHand(Objects::named("chosen")),
                    ])),
                },
            )
            .with_text("Whenever this creature attacks, you may return an instant or sorcery card exiled with this creature to its owner's hand."),
        )
}
