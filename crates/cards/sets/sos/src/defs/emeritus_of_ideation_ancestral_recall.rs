use crate::ids::EMERITUS_OF_IDEATION_ANCESTRAL_RECALL;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Emeritus of Ideation: Flying, ward {2}
// This creature enters prepared.
// Whenever this creature attacks, you may exile eight cards from your graveyard. If you do, this creature becomes prepared.
// // Ancestral Recall: Target player draws three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMERITUS_OF_IDEATION_ANCESTRAL_RECALL, "Emeritus of Ideation", "{3}{U}{U}", &["Human", "Wizard"], 5, 5)
        .with_keywords(&[Flying])
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(Ability::enters_prepared())
        .with_ability(
            Ability::when_attacks({
                let yours = ObjectFilter::card_in_graveyard().you_control();
                // The optional cost can be paid only with eight cards
                // there (rule 118.3).
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(yours.clone()),
                            what: Aggregate::Count,
                        },
                        n: 8,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::ChooseCards {
                                chooser: PlayerRef::Controller,
                                from: CardSource::Graveyard,
                                filter: yours,
                                min: 8,
                                max: 8,
                                destination: CardDestination::Exile,
                                rest: RestDestination::Stay,
                                together: vec![],
                            },
                            Effect::BecomePrepared(Objects::This),
                        ])),
                    },
                )
            })
            .with_text("Whenever this creature attacks, you may exile eight cards from your graveyard. If you do, this creature becomes prepared."),
        )
        .with_prepare_spell(
            CardDefinition::instant(EMERITUS_OF_IDEATION_ANCESTRAL_RECALL, "Ancestral Recall", "{U}").spell(
                vec![TargetSpec::player()],
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(3),
                },
            ),
        )
}
