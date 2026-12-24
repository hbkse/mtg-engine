use crate::helpers::*;
use crate::ids::DELIVER_UNTO_EVIL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deliver Unto Evil: Choose up to four target cards in your graveyard. If you control a Bolas planeswalker, return those cards to your hand. Otherwise, an opponent chooses two of them. Leave the chosen cards in your graveyard and put the rest into your hand.
// Exile Deliver Unto Evil.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DELIVER_UNTO_EVIL, "Deliver Unto Evil", "{2}{B}").spell(
        vec![
            TargetSpec::object(ObjectFilter::card_in_graveyard().you_own()).up_to(Amount::Fixed(4)),
        ],
        Effect::seq(vec![
            Effect::if_else(
                control_at_least(planeswalker().subtype("Bolas").you_control(), 1),
                Effect::ReturnToHand(Objects::EachTarget),
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::EachOpponent,
                        ObjectFilter::card_in_graveyard().among_targets(),
                        2,
                    )
                    .named("chosen"),
                    Effect::ReturnToHand(Objects::Matching(
                        ObjectFilter::card_in_graveyard().among_targets().except(
                            ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("chosen")),
                        ),
                    )),
                ]),
            ),
            Effect::exile(Objects::This),
        ]),
    )
}
