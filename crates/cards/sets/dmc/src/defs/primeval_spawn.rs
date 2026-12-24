use crate::ids::PRIMEVAL_SPAWN;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Primeval Spawn: If this creature would enter and it wasn't cast or no mana was spent to cast it, exile it instead.
// Vigilance, trample, lifelink
// When this creature leaves the battlefield, exile the top ten cards of your library. You may cast any number of spells with total mana value 10 or less from among them without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIMEVAL_SPAWN,
        "Primeval Spawn",
        "{5}{W}{U}{B}{R}{G}",
        &["Avatar"],
        10,
        10,
    )
    // Rules 614.1a, 614.12. The mana spent is 0 for an object that wasn't
    // cast, too.
    .with_ability(Ability::as_long_as(
        Condition::AmountEquals {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::ManaSpentToCast,
            },
            n: 0,
        },
        StaticAbility::Replace {
            event: ProposedEvent::Enters {
                what: ObjectFilter::attached_self(),
            },
            instead: Instead::Exile,
        },
    ))
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(10)),
                })
                .named("exiled"),
                Effect::cast_any_number(Objects::named("exiled"), true)
                    .total_mana_value_at_most(Amount::Fixed(10)),
            ]),
        )
        .with_text("When this creature leaves the battlefield, exile the top ten cards of your library. You may cast any number of spells with total mana value 10 or less from among them without paying their mana costs."),
    )
}
