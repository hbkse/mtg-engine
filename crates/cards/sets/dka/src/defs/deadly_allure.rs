use crate::ids::DEADLY_ALLURE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deadly Allure: Target creature gains deathtouch until end of turn and must be blocked this turn if able.
// Flashback {G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEADLY_ALLURE, "Deadly Allure", "{B}")
        .with_ability(Ability::flashback("{G}"))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature())],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::Static(StaticAbility::Restriction {
                        filter: ObjectFilter::attached_self(),
                        restriction: Restriction::must_be_blocked_if_able(),
                    }),
                ),
            ]),
        )
}
