use crate::helpers::*;
use crate::ids::NEVINYRRAL_URBORG_TYRANT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nevinyrral, Urborg Tyrant: Hexproof from artifacts, creatures, and enchantments
// When Nevinyrral enters, create a tapped 2/2 black Zombie creature token for each creature that died this turn.
// When Nevinyrral dies, you may pay {1}. When you do, destroy all artifacts, creatures, and enchantments.
pub fn card() -> CardDefinition {
    let types = [
        CardType::Artifact,
        CardType::Creature,
        CardType::Enchantment,
    ];
    CardDefinition::creature(NEVINYRRAL_URBORG_TYRANT, "Nevinyrral, Urborg Tyrant", "{3}{W}{U}{B}", &["Zombie", "Wizard"], 3, 6)
    .legendary()
    // Rules 702.11d / 702.11g.
    .with_ability(Ability::HexproofFrom(
        ObjectFilter::in_zone(FilterZone::Any).any_type(&types),
    ))
    .with_ability(
        Ability::when_enters(
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("cmr", token_ids::ZOMBIE_2_2_BLACK),
                Amount::creatures_died_this_turn(),
            )
            .tapped(),
        )
        .with_text("When Nevinyrral enters, create a tapped 2/2 black Zombie creature token for each creature that died this turn."),
    )
    .with_ability(
        Ability::when_dies(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: cost("{1}"),
                life: 0,
            },
            // Rule 603.12: "When you do".
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![],
                effect: Box::new(Effect::Destroy(Objects::Matching(
                    ObjectFilter::permanent().any_type(&types),
                ))),
            })),
            otherwise: None,
        })
        .with_text("When Nevinyrral dies, you may pay {1}. When you do, destroy all artifacts, creatures, and enchantments."),
    )
}
