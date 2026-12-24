use crate::ids::RUN_FOR_YOUR_LIFE;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Run for Your Life: One or two target creatures each gain haste until end of turn. They can't be blocked this turn except by creatures with haste.
// Escape—{2}{U}{R}, Exile four other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUN_FOR_YOUR_LIFE, "Run for Your Life", "{U}{R}")
        .spell(
            vec![TargetSpec::creature(), TargetSpec::creature().optional()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::EachTarget, Haste),
                Effect::restrict(
                    Objects::EachTarget,
                    Restriction::CantBeBlockedBy(ObjectFilter::creature().without_keyword(Haste)),
                ),
            ]),
        )
        .with_ability(Ability::escape("{2}{U}{R}", 4))
}
