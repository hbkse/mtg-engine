use crate::helpers::*;
use crate::ids::RAL_CRACKLING_WIT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Ral, Crackling Wit: Whenever you cast a noncreature spell, put a loyalty counter on Ral.
// +1: Create a 1/1 blue and red Otter creature token with prowess.
// −3: Draw three cards, then discard two cards.
// −10: Draw three cards. You get an emblem with "Instant and sorcery spells you cast have storm." (Whenever you cast an instant or sorcery spell, copy it for each spell cast before it this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        RAL_CRACKLING_WIT,
        "Ral, Crackling Wit",
        "{2}{U}{R}",
        "Ral",
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            put_counters(Objects::This, CounterKind::Loyalty, 1),
        )
        .with_text("Whenever you cast a noncreature spell, put a loyalty counter on Ral."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::create_tokens(token("blb", token_ids::OTTER), 1),
        )
        .with_text("+1: Create a 1/1 blue and red Otter creature token with prowess."),
    )
    .with_ability(
        Ability::loyalty(-3, vec![], Effect::seq(vec![Effect::draw(3), discard(2)]))
            .with_text("−3: Draw three cards, then discard two cards."),
    )
    .with_ability(
        Ability::loyalty(
            -10,
            vec![],
            Effect::seq(vec![
                Effect::draw(3),
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::Static(StaticAbility::SpellsYouCastHave {
                        spells: instant_or_sorcery_spell(),
                        ability: Box::new(Ability::storm()),
                    })],
                },
            ]),
        )
        .with_text("−10: Draw three cards. You get an emblem with \"Instant and sorcery spells you cast have storm.\""),
    )
}
