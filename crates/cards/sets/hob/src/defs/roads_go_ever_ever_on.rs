use crate::helpers::*;
use crate::ids::ROADS_GO_EVER_EVER_ON;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Roads Go Ever, Ever On: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I — Search your library for up to two basic Plains cards, exile them, then shuffle. You gain 2 life.
// II, III — Put a card exiled with this Saga into its owner's hand.
// IV — Whenever you attack this turn, target creature you control gets +1/+1 until end of turn for each Plains you control.
pub fn card() -> CardDefinition {
    let plains = count(ObjectFilter::permanent().subtype("Plains").you_control());
    CardDefinition::saga(ROADS_GO_EVER_EVER_ON, "Roads Go Ever, Ever On", "{1}{W}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::seq(vec![
                    Effect::search_library(ObjectFilter::basic_land_card_in_library().subtype("Plains"), 2, CardDestination::ExileWithSource),
                    Effect::gain_life(2),
                ]),
            )
            .with_text("I — Search your library for up to two basic Plains cards, exile them, then shuffle. You gain 2 life."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_exile().exiled_with_source(),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }.named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            )
            .with_text("II, III — Put a card exiled with this Saga into its owner's hand."),
        )
        .with_ability(
            Ability::chapter(
                &[4],
                vec![],
                Effect::delayed_targeting(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::attack(Who::You, 1))),
                    vec![TargetSpec::creature().you_control()],
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: plains.clone(),
                        toughness: plains,
                    },
                ),
            )
            .with_text("IV — Whenever you attack this turn, target creature you control gets +1/+1 until end of turn for each Plains you control."),
        )
}
