use crate::helpers::*;
use crate::ids::DEMON_OF_WAILING_AGONIES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Demon of Wailing Agonies: Flying
// Lieutenant — As long as you control your commander, this creature gets +2/+2 and has "Whenever this creature deals combat damage to a player, that player sacrifices a creature of their choice."
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEMON_OF_WAILING_AGONIES, "Demon of Wailing Agonies", "{3}{B}{B}", &["Demon"], 4, 4)
    .with_keywords(&[Keyword::Flying])
    .with_ability(lieutenant(Ability::anthem(ObjectFilter::attached_self(), 2, 2)))
    .with_ability(lieutenant(have(
        ObjectFilter::attached_self(),
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Triggering,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, that player sacrifices a creature of their choice."),
    )))
}
