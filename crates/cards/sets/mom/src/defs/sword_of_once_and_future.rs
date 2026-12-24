use crate::helpers::*;
use crate::ids::SWORD_OF_ONCE_AND_FUTURE;
use mtg_engine_core::ability::{Ability, DamageRecipient, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sword of Once and Future: Equipped creature gets +2/+2 and has protection from blue and from black.
// Whenever equipped creature deals combat damage to a player, surveil 2. Then you may cast an instant or sorcery spell with mana value 2 or less from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead.
// Equip {2}
pub fn card() -> CardDefinition {
    let protection = |c: Color| {
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any).color(c),
            )),
        })
    };
    CardDefinition::equipment(SWORD_OF_ONCE_AND_FUTURE, "Sword of Once and Future", "{3}", "{2}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        }))
        .with_ability(protection(Color::Blue))
        .with_ability(protection(Color::Black))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::surveil(2),
                    Effect::CastIfAble {
less: 0,
                        what: Objects::Matching(ObjectFilter::card_in_graveyard().you_control()),
                        player: PlayerRef::Controller,
                        free: true,
                        optional: true,
                        exiled_instead_of_graveyard: true,
                        cost: None,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        // "An instant or sorcery spell with mana value 2 or
                        // less": the spell as cast (601.3, 716.3), not the card.
                        spell_max_mana_value: None,
                        spells: Some(instant_or_sorcery_spell().max_mana_value(2)),
                    },
                ]),
            )
            .with_text("Whenever equipped creature deals combat damage to a player, surveil 2. Then you may cast an instant or sorcery spell with mana value 2 or less from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead."),
        )
}
