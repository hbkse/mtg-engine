use crate::ids::RISE_FALL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Rise // Fall
// Rise ({U}{B}, Sorcery): Return target creature card from a graveyard and target creature on the battlefield to their owners' hands.
// Fall ({B}{R}, Sorcery): Target player reveals two cards at random from their hand, then discards each nonland card revealed this way.
pub fn card() -> CardDefinition {
    let id = RISE_FALL;
    let their_hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Rise", "{U}{B}").spell(
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Creature)),
                TargetSpec::creature().separate_word(),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        ),
        CardDefinition::sorcery(id, "Fall", "{B}{R}").spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::ChooseAtRandom {
                    among: Objects::Matching(their_hand()),
                    filter: their_hand(),
                    count: 2,
                }
                .named("chosen"),
                Effect::Reveal(Objects::named("chosen")).named("revealed"),
                Effect::DiscardObjects(Objects::Matching(
                    their_hand()
                        .not_type(CardType::Land)
                        .among(Objects::named("revealed")),
                )),
            ]),
        ),
    )
}
