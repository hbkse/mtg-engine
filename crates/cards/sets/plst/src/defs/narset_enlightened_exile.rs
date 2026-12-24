use crate::helpers::*;
use crate::ids::NARSET_ENLIGHTENED_EXILE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Narset, Enlightened Exile: Creatures you control have prowess. (Whenever you cast a noncreature spell, the creature gets +1/+1 until end of turn.)
// Whenever Narset attacks, exile target noncreature, nonland card with mana value less than Narset's power from a graveyard and copy it. You may cast the copy without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NARSET_ENLIGHTENED_EXILE,
        "Narset, Enlightened Exile",
        "{1}{U}{R}{W}",
        &["Human", "Monk"],
        3,
        4,
    )
    .legendary()
    // Rule 613.1f.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control(),
        ability: Box::new(Ability::prowess()),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .not_type(CardType::Creature)
                    .not_type(CardType::Land)
                    .max_mana_value_amount(Amount::Plus(
                        Box::new(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        }),
                        -1,
                    )),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rules 707.12 / 608.2g: copy it, then cast the copy free.
                Effect::cast_copy_of(Objects::named("exiled"), true),
            ]),
        )
        .with_text("Whenever Narset attacks, exile target noncreature, nonland card with mana value less than Narset's power from a graveyard and copy it. You may cast the copy without paying its mana cost."),
    )
}
