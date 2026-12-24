use crate::helpers::*;
use crate::ids::SANDMAN_SHIFTING_SCOUNDREL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Sandman, Shifting Scoundrel: Sandman's power and toughness are each equal to the number of lands you control.
// Sandman can't be blocked by creatures with power 2 or less.
// {3}{G}{G}: Return this card and target land card from your graveyard to the battlefield tapped.
// (The last ability works only while this card is in the graveyard. The
// two cards return together.)
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        SANDMAN_SHIFTING_SCOUNDREL,
        "Sandman, Shifting Scoundrel",
        "{1}{G}{G}",
        &["Sand", "Elemental", "Villain"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
        power: lands(),
        toughness: lands(),
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
    .with_ability(
        activated(
            vec![mana("{3}{G}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Land),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .any_of(vec![any().this(), any().with(Predicate::IsTarget(0))]),
                ),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
            false,
            true,
            None,
        )
        .with_text("{3}{G}{G}: Return this card and target land card from your graveyard to the battlefield tapped."),
    )
}
