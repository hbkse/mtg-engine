use crate::helpers::*;
use crate::ids::FLAWLESS_FORGERY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Flawless Forgery: Casualty 3 (As you cast this spell, you may sacrifice a creature with power 3 or greater. When you do, copy this spell and you may choose a new target for the copy.)
// Exile target instant or sorcery card from an opponent's graveyard. Copy that card. You may cast the copy without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLAWLESS_FORGERY, "Flawless Forgery", "{3}{U}{U}")
        .with_ability(Ability::casualty(3))
        .spell(
            vec![TargetSpec::object(
                instant_or_sorcery_in_graveyard().controlled_by(ControllerFilter::Opponent),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::cast_copy_of(Objects::named("exiled"), true),
            ]),
        )
}
