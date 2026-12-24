use crate::helpers::*;
use crate::ids::SUNKEN_FIELD;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sunken Field: Enchant land
// Enchanted land has "{T}: Counter target spell unless its controller pays {1}."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SUNKEN_FIELD,
        "Sunken Field",
        "{1}{U}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::spell()],
                // Rule 118.12: "unless its controller pays".
                Effect::PayOrElse {
                    payer: PlayerRef::ControllerOfTarget(0),
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::counter(0))),
                },
            )
            .with_text("{T}: Counter target spell unless its controller pays {1}."),
        ),
    }))
}
