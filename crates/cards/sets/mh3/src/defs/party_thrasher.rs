use crate::helpers::*;
use crate::ids::PARTY_THRASHER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil, PlayerRef, ResolutionCost};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::turn::Step;

// Party Thrasher: Noncreature spells you cast from exile have convoke. (Each creature you tap while casting a noncreature spell from exile pays for {1} or one mana of that creature's color.)
// At the beginning of your first main phase, you may discard a card. If you do, exile the top two cards of your library, then choose one of them. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PARTY_THRASHER,
        "Party Thrasher",
        "{1}{R}",
        &["Lizard", "Wizard"],
        1,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: noncreature_spell().cast_from(FilterZone::Exile),
        ability: Box::new(Ability::Keyword(Keyword::Convoke)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(may_play_top(2, Some(1), PlayUntil::EndOfTurn))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your first main phase, you may discard a card. If you do, exile the top two cards of your library, then choose one of them. You may play that card this turn."),
    )
}
