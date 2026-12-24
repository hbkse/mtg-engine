use crate::helpers::*;
use crate::ids::GRYFFS_BOON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gryff's Boon: Enchant creature
// Enchanted creature gets +1/+0 and has flying.
// {3}{W}: Return this card from your graveyard to the battlefield attached to target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::aura(GRYFFS_BOON, "Gryff's Boon", "{W}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
        .with_ability(
            // Rule 303.4f: the effect says what the Aura enters attached to.
            from_graveyard(
                vec![mana("{3}{W}")],
                vec![TargetSpec::creature()],
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: Some(Objects::Target(0)),
                },
                true,
            )
            .with_text("{3}{W}: Return this card from your graveyard to the battlefield attached to target creature. Activate only as a sorcery."),
        )
}
