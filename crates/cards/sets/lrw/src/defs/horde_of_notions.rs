use crate::helpers::*;
use crate::ids::HORDE_OF_NOTIONS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Horde of Notions: Vigilance, trample, haste
// {W}{U}{B}{R}{G}: You may play target Elemental card from your graveyard without paying its mana cost.
pub fn card() -> CardDefinition {
    let target = || Objects::Target(0);
    CardDefinition::creature(
        HORDE_OF_NOTIONS,
        "Horde of Notions",
        "{W}{U}{B}{R}{G}",
        &["Elemental"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![mana("{W}{U}{B}{R}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .subtype("Elemental"),
            )],
            // Rule 305.9: a land is played as the land play, anything else cast.
            Effect::if_else(
                Condition::Matches {
                    what: target(),
                    filter: ObjectFilter::in_zone(FilterZone::Graveyard)
                        .with(Predicate::Type(vec![CardType::Land])),
                },
                Effect::Optional {
                    effect: Box::new(Effect::PlayLand(target())),
                },
                Effect::CastIfAble {
less: 0,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                    what: target(),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                },
            ),
        )
        .with_text("{W}{U}{B}{R}{G}: You may play target Elemental card from your graveyard without paying its mana cost."),
    )
}
