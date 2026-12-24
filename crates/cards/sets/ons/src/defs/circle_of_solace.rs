use crate::helpers::*;
use crate::ids::CIRCLE_OF_SOLACE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Circle of Solace: As this enchantment enters, choose a creature type.
// {1}{W}: The next time a creature of the chosen type would deal damage to you this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CIRCLE_OF_SOLACE, "Circle of Solace", "{3}{W}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}")],
                vec![],
                DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                    .next_time()
                    .from_sources(ObjectFilter::creature().chosen_type())
                    .effect(),
            )
            .with_text("{1}{W}: The next time a creature of the chosen type would deal damage to you this turn, prevent that damage."),
        )
}
