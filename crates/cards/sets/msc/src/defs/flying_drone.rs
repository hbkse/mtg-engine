use crate::helpers::*;
use crate::ids::FLYING_DRONE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Flying Drone: Flying, vigilance
// {1}{U}, {T}: Draw a card, then discard a card. This ability costs {1}{U} less to activate if another creature with flying entered the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLYING_DRONE, "Flying Drone", "{1}{U}", &["Robot", "Scout"], 1, 2)
.also_type(CardType::Artifact)
.with_keywords(&[Keyword::Flying, Keyword::Vigilance])
.with_ability(Ability::Activated(ActivatedAbility::new(
        vec![mana("{1}{U}"), Cost::Tap],
        vec![],
        Effect::seq(vec![Effect::draw(1), discard(1)]),
    )
    .costing_mana_less_if(
        "{1}{U}",
        // Rule 110.2: under your control as it entered.
        Condition::happened_this_turn(
            EventFilter::enters(ObjectFilter::creature().with_keyword(Keyword::Flying).other()).by(Who::You),
        ),
    )).with_text("{1}{U}, {T}: Draw a card, then discard a card. This ability costs {1}{U} less to activate if another creature with flying entered the battlefield under your control this turn."))
}
