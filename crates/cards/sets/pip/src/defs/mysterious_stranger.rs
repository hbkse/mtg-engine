use crate::helpers::*;
use crate::ids::MYSTERIOUS_STRANGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Mysterious Stranger: Flash
// When this creature enters, for each graveyard with an instant or sorcery card in it, exile target instant or sorcery card from that graveyard. If two or more cards are exiled this way, choose one of them at random and copy it. You may cast the copy without paying its mana cost.
pub fn card() -> CardDefinition {
    let from_graveyard_of = |owner: ControllerFilter| {
        TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .any_type(&[CardType::Instant, CardType::Sorcery])
                .owned_by(owner),
        )
        .if_able()
    };
    CardDefinition::creature(MYSTERIOUS_STRANGER, "Mysterious Stranger", "{2}{R}{R}", &["Human", "Rogue"], 3, 2)
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                // Rule 404.1: a graveyard is its owner's.
                vec![
                    from_graveyard_of(ControllerFilter::You),
                    from_graveyard_of(ControllerFilter::Opponent),
                ],
                Effect::seq(vec![
                    Effect::exile(Objects::EachTarget).named("exiled"),
                    // Copying one of them belongs to the "if" (with only one
                    // exiled, there's no copy to cast).
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("exiled"),
                            n: 2,
                        },
                        Effect::seq(vec![
                            Effect::ChooseAtRandom {
                                among: Objects::named("exiled"),
                                filter: ObjectFilter::card_in_exile(),
                                count: 1,
                            }
                            .named("chosen"),
                            // Rule 707.12: cast as this resolves, or not at all.
                            Effect::cast_copy_of(Objects::named("chosen"), true),
                        ]),
                    ),
                ]),
            )
            .with_text("When this creature enters, for each graveyard with an instant or sorcery card in it, exile target instant or sorcery card from that graveyard. If two or more cards are exiled this way, choose one of them at random and copy it. You may cast the copy without paying its mana cost."),
        )
}
