use crate::helpers::nonland_permanent;
use crate::ids::VALGAVOTH_TERROR_EATER;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword::Flying, Keyword::Lifelink, ProposedEvent, StaticAbility,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, Predicate};

// Valgavoth, Terror Eater: Flying, lifelink
// Ward—Sacrifice three nonland permanents.
// If a card you didn't control would be put into an opponent's graveyard from anywhere, exile it instead.
// During your turn, you may play cards exiled with Valgavoth. If you cast a spell this way, pay life equal to its mana value rather than pay its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALGAVOTH_TERROR_EATER,
        "Valgavoth, Terror Eater",
        "{6}{B}{B}{B}",
        &["Elder", "Demon"],
        9,
        9,
    )
    .legendary()
    .with_keywords(&[Flying, Lifelink])
    .with_ability(Ability::ward_with(
        ResolutionCost::SacrificeSeveral {
            filter: nonland_permanent(),
            count: 3,
        },
        "Sacrifice three nonland permanents.",
    ))
    // Rules 614.1a / 607.2a: exiled "with" Valgavoth for its last ability.
    // "A card": no token; "from anywhere": any zone.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::in_zone(FilterZone::Any)
                .represented_by_card()
                .owned_by(ControllerFilter::Opponent)
                .with(Predicate::Not(Box::new(Predicate::Controller(
                    ControllerFilter::You,
                )))),
        },
        instead: Instead::ExileWithSource(None),
    }))
    // Rules 601.3 / 118.9b.
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_exile().exiled_with_source(),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: Some(Condition::YourTurn),
        additional_costs: vec![],
        life_for_mana_value: true,
    }))
}
