use crate::ids::GLOWCAP_LANTERN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Glowcap Lantern: Equipped creature has "You may look at the top card of your library any time" and "Whenever this creature attacks, it explores." (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on that creature, then put the card back or put it into your graveyard.)
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GLOWCAP_LANTERN, "Glowcap Lantern", "{G}", "{2}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Static(StaticAbility::MayLookAtTopOfLibrary)),
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::when_attacks(Effect::explore())
                    .with_text("Whenever this creature attacks, it explores."),
            ),
        }))
}
