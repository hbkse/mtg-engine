use crate::helpers::*;
use crate::ids::MIRAGE_MIRROR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mirage Mirror: {2}: This artifact becomes a copy of target artifact, creature, enchantment, or land until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIRAGE_MIRROR, "Mirage Mirror", "{3}")
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
                CardType::Artifact,
                CardType::Creature,
                CardType::Enchantment,
                CardType::Land,
            ]))],
            Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::Target(0),
                except: Default::default(),
                keep_this_ability: false,
                until_end_of_turn: true,
            },
        )
        .with_text("{2}: This artifact becomes a copy of target artifact, creature, enchantment, or land until end of turn."),
    )
}
