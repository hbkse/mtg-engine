use crate::helpers::*;
use crate::ids::THE_NEEDS_OF_THE_MANY;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// The Needs of the Many: As an additional cost to cast this spell, sacrifice a creature.
// Creatures you control gain hexproof and indestructible until end of turn. You gain hexproof until end of turn. Prevent all damage that would be dealt to you this turn. Exile The Needs of the Many.
pub fn card() -> CardDefinition {
    let creatures = || Objects::Matching(creatures_you_control());
    CardDefinition::instant(THE_NEEDS_OF_THE_MANY, "The Needs of the Many", "{1}{W}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(creatures(), Keyword::Hexproof),
                Effect::gain_keyword(creatures(), Keyword::Indestructible),
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::you_have(
                    Ability::Keyword(Keyword::Hexproof),
                ))]),
                Effect::prevent_damage_to_players(PlayerRef::Controller),
                Effect::exile(Objects::This),
            ]),
        )
}
