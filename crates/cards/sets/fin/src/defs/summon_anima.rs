use crate::helpers::*;
use crate::ids::SUMMON_ANIMA;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Summon: Anima: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I, II, III — Pain — You draw a card and you lose 1 life.
// IV — Oblivion — Each opponent sacrifices a creature of their choice and loses 3 life.
// Menace
pub fn card() -> CardDefinition {
    CardDefinition::saga(SUMMON_ANIMA, "Summon: Anima", "{4}{B}{B}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Horror"])
        .with_pt(4, 4)
        .with_keywords(&[Menace])
        .with_ability(
            Ability::chapter(
                &[1, 2, 3],
                vec![],
                Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
            )
            .with_text("I, II, III — Pain — You draw a card and you lose 1 life."),
        )
        .with_ability(
            Ability::chapter(
                &[4],
                vec![],
                Effect::seq(vec![
                    Effect::PlayerSacrifices {
                        // Rule 101.4: each player chooses in turn order, then all of them
                        // are sacrificed at once.
                        player: PlayerRef::EachOpponent,
                        filter: ObjectFilter::creature(),
                        count: Amount::Fixed(1),
                    },
                    lose(3, PlayerRef::EachOpponent),
                ]),
            )
            .with_text("IV — Oblivion — Each opponent sacrifices a creature of their choice and loses 3 life."),
        )
}
