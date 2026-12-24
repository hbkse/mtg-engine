use crate::helpers::*;
use crate::ids::INCITE_WAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Incite War: Choose one —
// • Creatures target player controls attack this turn if able.
// • Creatures you control gain first strike until end of turn.
// Entwine {2} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(INCITE_WAR, "Incite War", "{2}{R}")
        .with_ability(Ability::entwine("{2}"))
        .modal(vec![
            (
                vec![TargetSpec::player()],
                Effect::player_gets(
                    PlayerRef::Target(0),
                    StaticAbility::Restriction {
                        filter: ObjectFilter::creature().you_control(),
                        restriction: Restriction::attacks_this_turn_if_able(),
                    },
                ),
            ),
            (
                vec![],
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::FirstStrike,
                ),
            ),
        ])
}
