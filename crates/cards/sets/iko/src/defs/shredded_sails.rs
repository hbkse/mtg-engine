use crate::ids::SHREDDED_SAILS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shredded Sails: Choose one —
// • Destroy target artifact.
// • Shredded Sails deals 4 damage to target creature with flying.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHREDDED_SAILS, "Shredded Sails", "{1}{R}")
        .with_ability(Ability::cycling("{2}"))
        .modal(vec![
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::creature().with_keyword(Keyword::Flying),
                )],
                Effect::damage(4, 0),
            ),
        ])
}
