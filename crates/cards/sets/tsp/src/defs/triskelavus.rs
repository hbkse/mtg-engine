use crate::helpers::*;
use crate::ids::TRISKELAVUS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Triskelavus: Flying
// This creature enters with three +1/+1 counters on it.
// {1}, Remove a +1/+1 counter from this creature: Create a 1/1 colorless Triskelavite artifact creature token with flying. It has "Sacrifice this token: This token deals 1 damage to any target."
pub fn card() -> CardDefinition {
    // No exact Scryfall counterpart (its token's text is only "Flying"): inline.
    let triskelavite = CardDefinition::creature_token("Triskelavite", &[], &["Triskelavite"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("Sacrifice this token: This token deals 1 damage to any target."),
        );
    CardDefinition::creature(TRISKELAVUS, "Triskelavus", "{7}", &["Construct"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::RemoveCounters {
                        counter: CounterKind::PlusOnePlusOne,
                        count: 1,
                    },
                ],
                vec![],
                Effect::create_tokens(triskelavite, 1),
            )
            .with_text("{1}, Remove a +1/+1 counter from this creature: Create a 1/1 colorless Triskelavite artifact creature token with flying. It has \"Sacrifice this token: This token deals 1 damage to any target.\""),
        )
}
