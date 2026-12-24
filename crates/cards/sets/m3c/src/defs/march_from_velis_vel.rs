use crate::ids::MARCH_FROM_VELIS_VEL;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// March from Velis Vel: Choose a nonbasic land type. Each land you control of that type becomes a copy of target creature you control until end of turn and gains haste until end of turn.
// Flashback {4}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MARCH_FROM_VELIS_VEL, "March from Velis Vel", "{2}{U}")
        .with_ability(Ability::flashback("{4}{U}"))
        .spell(
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::ChooseNonbasicLandType,
                // Rule 611.2c: the lands that have the type now; as copies
                // they may not.
                Effect::call(
                    "lands",
                    Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control()
                            .chosen_type(),
                    ),
                ),
                Effect::BecomeCopy {
                    what: Objects::named("lands"),
                    of: Objects::Target(0),
                    except: CopyExceptions::default(),
                    keep_this_ability: false,
                    until_end_of_turn: true,
                },
                Effect::gain_keyword(Objects::named("lands"), Keyword::Haste),
            ]),
        )
}
