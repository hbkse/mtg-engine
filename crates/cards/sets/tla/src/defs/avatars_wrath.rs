use crate::ids::AVATARS_WRATH;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Avatar's Wrath: Choose up to one target creature, then airbend all other creatures. (Exile them. While each one is exiled, its owner may cast it for {2} rather than its mana cost.)
// Until your next turn, your opponents can't cast spells from anywhere other than their hands.
// Exile Avatar's Wrath.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AVATARS_WRATH, "Avatar's Wrath", "{2}{W}{W}").spell(
        vec![TargetSpec::creature().optional()],
        Effect::seq(vec![
            Effect::airbend(Objects::Matching(
                ObjectFilter::creature().other_than_target(0),
            )),
            Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                Ability::Static(StaticAbility::CantCast {
                    spells: ObjectFilter::spell().not_cast_from_hand(),
                    casters: Who::Opponent,
                }),
            ]))),
            Effect::exile(Objects::This),
        ]),
    )
}
