use crate::ids::WHISPERSTEEL_DAGGER;
use mtg_engine_core::ability::{Ability, DamageRecipient, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Whispersteel Dagger: Equipped creature gets +2/+0.
// Whenever equipped creature deals combat damage to a player, you may cast a creature spell from that player's graveyard this turn, and you may spend mana as though it were mana of any color to cast that spell.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    // "That player" is fixed as the ability resolves.
    let creature_cards = || {
        ObjectFilter::card_in_graveyard()
            .owned_by(ControllerFilter::TriggeringPlayer)
            .with_type(CardType::Creature)
    };
    CardDefinition::equipment(WHISPERSTEEL_DAGGER, "Whispersteel Dagger", "{2}{B}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                // Rules 601.3 / 611.2c: a permission for the rest of the turn,
                // for creature cards put there later too; used up by the one
                // spell it lets you cast.
                Effect::grant_player_abilities(vec![
                    Ability::Static(StaticAbility::MayPlay {
                        filter: creature_cards(),
                        cast_only: true,
                        free: false,
                        once_per_type: false,
                        condition: Some(Condition::PermissionUnusedThisTurn),
                        additional_costs: vec![],
                        life_for_mana_value: false,
                        exiled_instead_of_graveyard: false,
                    }),
                    // Rule 609.4b.
                    Ability::Static(StaticAbility::AnyColorForSpells {
                        spells: creature_cards(),
                    }),
                ]),
            )
            .with_text("Whenever equipped creature deals combat damage to a player, you may cast a creature spell from that player's graveyard this turn, and you may spend mana as though it were mana of any color to cast that spell."),
        )
}
