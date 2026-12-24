use crate::helpers::*;
use crate::ids::SWASHBUCKLERS_WHIP;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Swashbuckler's Whip: Equipped creature has reach, "{2}, {T}: Tap target artifact or creature," and "{8}, {T}: Discover 10." (Exile cards from the top of your library until you exile a nonland card with mana value 10 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SWASHBUCKLERS_WHIP, "Swashbuckler's Whip", "{1}", "{1}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![mana("{2}"), Cost::Tap],
                    vec![TargetSpec::object(artifact_or_creature())],
                    Effect::Tap(Objects::Target(0)),
                )
                .with_text("{2}, {T}: Tap target artifact or creature"),
            ),
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![mana("{8}"), Cost::Tap],
                    vec![],
                    Effect::discover(PlayerRef::Controller, Amount::Fixed(10)),
                )
                .with_text("{8}, {T}: Discover 10."),
            ),
        }))
}
