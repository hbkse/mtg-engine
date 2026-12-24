use crate::ids::OGRE_HEAD_HELM;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Ogre-Head Helm: Equipped creature gets +2/+2.
// Whenever this creature or equipped creature deals combat damage to a player, you may sacrifice it. If you do, discard your hand, then draw three cards.
// Reconfigure {3} ({3}: Attach to target creature you control; or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGRE_HEAD_HELM,
        "Ogre-Head Helm",
        "{1}{R}",
        &["Equipment", "Ogre"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(
        // "It" is the creature that dealt the damage: the equipped creature,
        // not this Equipment, when it's attached (Scryfall ruling).
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent()
                    .any_of(vec![ObjectFilter::attached_self(), ObjectFilter::attached()]),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering)),
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                    Effect::draw(3),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature or equipped creature deals combat damage to a player, you may sacrifice it. If you do, discard your hand, then draw three cards."),
    )
    .with_reconfigure("{3}")
}
