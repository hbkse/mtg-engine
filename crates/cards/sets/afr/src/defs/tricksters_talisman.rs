use crate::helpers::*;
use crate::ids::TRICKSTERS_TALISMAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Trickster's Talisman: Invoke Duplicity — Equipped creature gets +1/+1 and has "Whenever this creature deals combat damage to a player, you may sacrifice Trickster's Talisman. If you do, create a token that's a copy of this creature."
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(TRICKSTERS_TALISMAN, "Trickster's Talisman", "{U}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::this_deals_combat_damage_to_player(),
                    vec![],
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Sacrifice {
                            filter: ObjectFilter::permanent().granting_source(),
                        },
                        then: Some(Box::new(token_copy(Objects::This, Default::default()))),
                        otherwise: None,
                    },
                )
                .with_text("Whenever this creature deals combat damage to a player, you may sacrifice Trickster's Talisman. If you do, create a token that's a copy of this creature."),
            ),
        }))
}
