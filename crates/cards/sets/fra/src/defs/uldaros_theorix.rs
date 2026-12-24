use crate::ids::ULDAROS_THEORIX;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Uldaros Theorix: Flying When Uldaros Theorix enters, if you cast him, exile up to one target nonland card of each card type from your graveyard. Copy those cards. You may cast any number of spells with total mana value 6 or less from among the copies without paying their mana costs. (Permanent spells cast this way become tokens.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULDAROS_THEORIX,
        "Uldaros Theorix",
        "{3}{U}{B}{B}",
        &["Elder", "Sphinx"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            // "Up to one target nonland card of each card type" (rule
            // 205.2a).
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .not_type(CardType::Land),
            )
            .one_per_card_type()],
            Effect::seq(vec![
                Effect::exile(Objects::EachTarget).named("exiled"),
                Effect::CastCopiesWithTotalManaValue {
                    what: Objects::named("exiled"),
                    max_total: Amount::Fixed(6),
                },
            ]),
        )
        .with_text("When Uldaros Theorix enters, if you cast him, exile up to one target nonland card of each card type from your graveyard. Copy those cards. You may cast any number of spells with total mana value 6 or less from among the copies without paying their mana costs."),
    )
}
