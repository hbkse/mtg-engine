use crate::helpers::*;
use crate::ids::CAUSTIC_TAR;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Caustic Tar: Enchant land
// Enchanted land has "{T}: Target player loses 3 life."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CAUSTIC_TAR,
        "Caustic Tar",
        "{4}{B}{B}",
        ObjectFilter::permanent().with_type(Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::player()],
                lose(3, PlayerRef::Target(0)),
            )
            .with_text("{T}: Target player loses 3 life."),
        ),
    }))
}
