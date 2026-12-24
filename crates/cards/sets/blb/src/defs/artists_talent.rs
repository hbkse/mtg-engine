use crate::helpers::*;
use crate::ids::ARTISTS_TALENT;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Artist's Talent: (Gain the next level as a sorcery to add its ability.)
// Whenever you cast a noncreature spell, you may discard a card. If you do, draw a card.
// {2}{R}: Level 2
// Noncreature spells you cast cost {1} less to cast.
// {2}{R}: Level 3
// If a source you control would deal noncombat damage to an opponent or a permanent an opponent controls, it deals that much damage plus 2 instead.
pub fn card() -> CardDefinition {
    CardDefinition::class(ARTISTS_TALENT, "Artist's Talent", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(noncreature_spell()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you cast a noncreature spell, you may discard a card. If you do, draw a card."),
        )
        .class_level(
            2,
            "{2}{R}",
            vec![Ability::Static(StaticAbility::CostReduction {
                spells: noncreature_spell(),
                amount: 1,
                per: None,
            })],
        )
        .class_level(
            3,
            "{2}{R}",
            vec![Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::DamageDealt {
                    source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
                    opponents_only: true,
                    to_player: None,
                    combat: Some(false),
                    to: None,
                },
                instead: Instead::Plus(Amount::Fixed(2)),
            })],
        )
}
