use crate::helpers::*;
use crate::ids::DRAIN_LIFE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Drain Life: Spend only black mana on X.
// Drain Life deals X damage to any target. You gain life equal to the damage dealt, but not more life than the player's life total before the damage was dealt, the planeswalker's loyalty before the damage was dealt, or the creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DRAIN_LIFE, "Drain Life", "{X}{1}{B}")
        // Rules 107.3 / 601.2h.
        .with_ability(Ability::SpendOnlyColorOnX(Color::Black.into()))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                // The cap is kept in X, before the damage; the damage is the X the spell was
                // cast with (rule 107.3).
                Effect::SetX(life_from_damage_cap()),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::ValueOfX,
                    },
                }
                .named("damaged"),
                // Rules 120.3 / 608.2h: the damage actually dealt, capped.
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Min(vec![Amount::named("damaged"), Amount::X]),
                },
            ]),
        )
}
