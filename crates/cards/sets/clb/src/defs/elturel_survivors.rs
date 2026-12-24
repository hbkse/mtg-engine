use crate::helpers::*;
use crate::ids::ELTUREL_SURVIVORS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Elturel Survivors: Trample, myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
// As long as this creature is attacking, it gets +X/+0, where X is the number of lands defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELTUREL_SURVIVORS,
        "Elturel Survivors",
        "{3}{R}",
        &["Tiefling", "Peasant"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::myriad())
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().attacking(),
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .controlled_by(ControllerFilter::DefendingPlayer),
            ),
            toughness: Amount::Fixed(0),
        },
    ))
}
