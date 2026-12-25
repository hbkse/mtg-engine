use crate::helpers::*;
use crate::ids::WORLDHEART_PHOENIX;
use mtg_engine_core::ability::*;
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Worldheart Phoenix: Flying
// You may cast this card from your graveyard by paying {W}{U}{B}{R}{G} rather than paying its mana cost. If you do, it enters with two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WORLDHEART_PHOENIX,
        "Worldheart Phoenix",
        "{3}{R}",
        &["Phoenix"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 601.3: cast from the graveyard, only with the alternative cost.
    .with_ability(Ability::CastFromGraveyardUsing(AlternativeCost::Printed))
    .with_ability(Ability::AlternativeCost {
        cost: cost("{W}{U}{B}{R}{G}"),
        condition: Some(Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::card_in_graveyard(),
        }),
        additional: vec![],
        spend_only_mana_from: None,
    })
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: Some(Condition::All(vec![
            Condition::CastByItsPermission,
            Condition::AlternativeCostPaid(AlternativeCost::Printed),
        ])),
    }))
}
