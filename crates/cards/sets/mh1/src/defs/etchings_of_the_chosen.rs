use crate::helpers::*;
use crate::ids::ETCHINGS_OF_THE_CHOSEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Etchings of the Chosen: As this enchantment enters, choose a creature type.
// Creatures you control of the chosen type get +1/+1.
// {1}, Sacrifice a creature of the chosen type: Target creature you control gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ETCHINGS_OF_THE_CHOSEN, "Etchings of the Chosen", "{1}{W}{B}")
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
    .with_ability(Ability::anthem(creatures_you_control().chosen_type(), 1, 1))
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(ObjectFilter::creature().chosen_type()),
            ],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        )
        .with_text("{1}, Sacrifice a creature of the chosen type: Target creature you control gains indestructible until end of turn."),
    )
}
