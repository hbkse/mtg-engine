use crate::ids::ROOTING_MOLOCH;
use mtg_engine_core::ability::{Ability, KeywordAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rooting Moloch: When this creature enters, exile target card with a cycling ability from your graveyard. Until the end of your next turn, you may play that card.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROOTING_MOLOCH, "Rooting Moloch", "{4}{R}", &["Lizard"], 4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_keyword_ability(KeywordAbility::Cycling, true),
                )],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfYourNextTurn,
                        free: false,
                        cast_only: false,
                        terms: Default::default(),
                    },
                ]),
            )
            .with_text("When this creature enters, exile target card with a cycling ability from your graveyard. Until the end of your next turn, you may play that card."),
        )
        .with_ability(Ability::cycling("{2}"))
}
