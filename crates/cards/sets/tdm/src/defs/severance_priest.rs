use crate::helpers::*;
use crate::ids::SEVERANCE_PRIEST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef,
    Quantity, RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Severance Priest: Deathtouch
// When this creature enters, target opponent reveals their hand. You may choose a nonland card from it. If you do, exile that card.
// When this creature leaves the battlefield, the exiled card's owner creates an X/X white Spirit creature token, where X is the mana value of the exiled card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEVERANCE_PRIEST,
        "Severance Priest",
        "{W}{B}{G}",
        &["Djinn", "Cleric"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        // Rule 607.2a: exiled "with" it, for the leaves trigger.
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::ExileWithSource,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("When this creature enters, target opponent reveals their hand. You may choose a nonland card from it. If you do, exile that card."),
    )
    .with_ability(
        // Rule 111.2: the exiled card's owner is the token's creator, as
        // many players as own an exiled card.
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::card_in_exile()
                                    .exiled_with_source()
                                    .owned_by(ControllerFilter::ThatPlayer),
                            ),
                            what: Aggregate::Count,
                        },
                        n: 1,
                    },
                    Effect::sized_tokens_for(
                        PlayerRef::ThatPlayer,
                        token("tdm", token_ids::SPIRIT_X_X_WHITE),
                        Amount::Fixed(1),
                        Amount::Quantity {
                            of: Objects::ExiledWithThis,
                            what: Quantity::ManaValue,
                        },
                    ),
                )),
            },
        )
        .with_text("When this creature leaves the battlefield, the exiled card's owner creates an X/X white Spirit creature token, where X is the mana value of the exiled card."),
    )
}
