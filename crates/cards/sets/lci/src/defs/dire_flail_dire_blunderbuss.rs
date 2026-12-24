use crate::helpers::*;
use crate::ids::DIRE_FLAIL_DIRE_BLUNDERBUSS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate, SourceRelation, TargetSpec};

// Dire Flail: Equipped creature gets +2/+0.
// Equip {1}
// Craft with artifact {3}{R}{R} ({3}{R}{R}, Exile this artifact, Exile another artifact you control or an artifact card from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Dire Blunderbuss: Equipped creature gets +3/+0 and has "Whenever this creature attacks, you may sacrifice an artifact other than Dire Blunderbuss. When you do, this creature deals damage equal to its power to target creature."
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DIRE_FLAIL_DIRE_BLUNDERBUSS, "Dire Flail", "{R}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(craft_with("artifact", CardType::Artifact, "{3}{R}{R}"))
        .with_back_face(
            CardDefinition::equipment(DIRE_FLAIL_DIRE_BLUNDERBUSS, "Dire Blunderbuss", "", "{1}")
                .with_color_indicator(&[Color::Red])
                .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
                // Rule 201.5a: "Dire Blunderbuss" is the Equipment that
                // granted the ability.
                .with_ability(Ability::Static(StaticAbility::GrantAbility {
                    filter: ObjectFilter::attached(),
                    ability: Box::new(
                        Ability::triggered(
                            Trigger::this_attacks(),
                            vec![],
                            Effect::PayOrElse {
                                payer: PlayerRef::Controller,
                                cost: ResolutionCost::Sacrifice {
                                    filter: ObjectFilter::permanent()
                                        .with_type(CardType::Artifact)
                                        .with(!Predicate::Source(SourceRelation::Granter)),
                                },
                                then: Some(Box::new(Effect::ReflexiveTrigger {
                                    targets: vec![TargetSpec::creature()],
                                    effect: Box::new(Effect::DealDamage {
                                        from: Objects::This,
                                        to: DamageTo::Target(0),
                                        amount: Amount::Quantity {
                                            of: Objects::This,
                                            what: Quantity::Power,
                                        },
                                    }),
                                })),
                                otherwise: None,
                            },
                        )
                        .with_text("Whenever this creature attacks, you may sacrifice an artifact other than Dire Blunderbuss. When you do, this creature deals damage equal to its power to target creature."),
                    ),
                })),
        )
}
