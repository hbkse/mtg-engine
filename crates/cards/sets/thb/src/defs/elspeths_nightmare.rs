use crate::helpers::*;
use crate::ids::ELSPETHS_NIGHTMARE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elspeth's Nightmare: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Destroy target creature an opponent controls with power 2 or less.
// II — Target opponent reveals their hand. You choose a noncreature, nonland card from it. That player discards that card.
// III — Exile target opponent's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::saga(ELSPETHS_NIGHTMARE, "Elspeth's Nightmare", "{2}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(opponents_creatures().max_power(2))],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("I — Destroy target creature an opponent controls with power 2 or less."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_hand()
                            .controlled_by_target(0)
                            .not_type(CardType::Creature)
                            .not_type(CardType::Land),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }.named("chosen"),
                    Effect::DiscardObjects(Objects::named("chosen")),
                ]),
            )
            .with_text("II — Target opponent reveals their hand. You choose a noncreature, nonland card from it. That player discards that card."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::opponent()],
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard().controlled_by_target(0),
                )),
            )
            .with_text("III — Exile target opponent's graveyard."),
        )
}
