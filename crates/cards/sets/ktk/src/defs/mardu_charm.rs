use crate::helpers::*;
use crate::ids::MARDU_CHARM;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mardu Charm: Choose one —
// • Mardu Charm deals 4 damage to target creature.
// • Create two 1/1 white Warrior creature tokens. They gain first strike until end of turn.
// • Target opponent reveals their hand. You choose a noncreature, nonland card from it. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MARDU_CHARM, "Mardu Charm", "{R}{W}{B}").modal(vec![
        (vec![TargetSpec::creature()], Effect::damage(4, 0)),
        (
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("ktk", token_ids::WARRIOR_1_1_WHITE), 2)
                    .named("created"),
                Effect::gain_keyword(Objects::named("created"), Keyword::FirstStrike),
            ]),
        ),
        (
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand()
                    .not_type(CardType::Creature)
                    .not_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ),
    ])
}
