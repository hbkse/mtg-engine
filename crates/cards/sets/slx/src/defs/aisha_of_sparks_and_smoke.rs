use crate::helpers::*;
use crate::ids::AISHA_OF_SPARKS_AND_SMOKE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Aisha of Sparks and Smoke: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// {R/W}: Aisha of Sparks and Smoke gains first strike until end of turn.
// Whenever Aisha deals combat damage, you may cast a sorcery spell from your hand with mana value less than or equal to that damage without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AISHA_OF_SPARKS_AND_SMOKE, "Aisha of Sparks and Smoke", "{1}{R}{R}", &["Human", "Warrior"], 4, 2)
        .legendary()
        .with_ability(Ability::prowess())
        .with_ability(
            Ability::activated(vec![mana("{R/W}")], vec![], Effect::gain_keyword(Objects::This, Keyword::FirstStrike))
                .with_text("{R/W}: Aisha of Sparks and Smoke gains first strike until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                // Rule 603.2c: once for all the damage it deals at once,
                // "that damage" the total.
                Trigger::deals_damage(ObjectFilter::attached_self(), Some(true), DamageRecipient::Anything),
                vec![],
                // Rule 608.2g: cast while the ability resolves; the spell's
                // mana value, as cast (601.3).
                Effect::CastAnyNumber {
                    what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                    free: true,
                    play_lands: false,
                    spells: Some(
                        ObjectFilter::spell()
                            .with_type(CardType::Sorcery)
                            .max_mana_value_amount(Amount::EventAmount),
                    ),
                    max_total_mana_value: None,
                    exiled_instead_of_graveyard: false,
                    max: Some(1),
                },
            )
            .with_text("Whenever Aisha deals combat damage, you may cast a sorcery spell from your hand with mana value less than or equal to that damage without paying its mana cost."),
        )
}
