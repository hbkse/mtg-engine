use crate::helpers::*;
use crate::ids::GILDED_CERODON;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Gilded Cerodon: Whenever this creature attacks, if you control a Desert or there is a Desert card in your graveyard, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GILDED_CERODON, "Gilded Cerodon", "{4}{R}", &["Beast"], 4, 4)
        .with_ability(
            Ability::triggered_if(
                Trigger::this_attacks(),
                Condition::Any(vec![
                    control_at_least(ObjectFilter::permanent().subtype("Desert"), 1),
                    Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::card_in_graveyard()
                                .you_own()
                                .subtype("Desert"),
                        ),
                        n: 1,
                    },
                ]),
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
            )
            .with_text("Whenever this creature attacks, if you control a Desert or there is a Desert card in your graveyard, target creature can't block this turn."),
        )
}
