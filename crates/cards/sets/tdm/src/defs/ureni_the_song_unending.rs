use crate::helpers::*;
use crate::ids::URENI_THE_SONG_UNENDING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Ureni, the Song Unending: Flying, protection from white and from black
// When Ureni enters, it deals X damage divided as you choose among any number of target creatures and/or planeswalkers your opponents control, where X is the number of lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URENI_THE_SONG_UNENDING,
        "Ureni, the Song Unending",
        "{5}{G}{U}{R}",
        &["Spirit", "Dragon"],
        10,
        10,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    // Rule 702.16g: "from white and from black" is two protection abilities.
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            // Rules 601.2d / 603.3d: X is computed, and divided, as the
            // ability is put on the stack.
            vec![
                TargetSpec::object(creature_or_planeswalker().opponent_controls())
                    .divided_amount(count(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    )),
            ],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
        .with_text("When Ureni enters, it deals X damage divided as you choose among any number of target creatures and/or planeswalkers your opponents control, where X is the number of lands you control."),
    )
}
