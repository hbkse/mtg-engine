use crate::ids::OILDEEP_GEARHULK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Oildeep Gearhulk: Lifelink, ward {1}
// When this creature enters, look at target player's hand. You may choose a card from it. If you do, that player discards that card, then draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OILDEEP_GEARHULK,
        "Oildeep Gearhulk",
        "{U}{U}{B}{B}",
        &["Construct"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(Ability::ward("{1}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                // Rule 701.9a: a card put from a hand into the graveyard
                // is discarded.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("taken"),
                        n: 1,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(1),
                    },
                ),
            ]),
        )
        .with_text("When this creature enters, look at target player's hand. You may choose a card from it. If you do, that player discards that card, then draws a card."),
    )
}
