use crate::helpers::*;
use crate::ids::TAWNOS_SOLEMN_SURVIVOR;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tawnos, Solemn Survivor: {2}, {T}: Create a token that's a copy of up to one target artifact token you control. Mill two cards.
// {1}{W}{U}{B}, {T}, Sacrifice two artifact tokens, Exile an artifact or creature card from your graveyard: Create a token that's a copy of the exiled card, except it's an artifact in addition to its other types. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let artifact_token = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .token(true)
            .you_control()
    };
    CardDefinition::creature(TAWNOS_SOLEMN_SURVIVOR, "Tawnos, Solemn Survivor", "{1}{U}", &["Human", "Artificer"], 1, 3)
.legendary()
.with_ability(Ability::activated(
    vec![mana("{2}"), Cost::Tap],
    vec![TargetSpec::object(artifact_token()).optional()],
    Effect::seq(vec![
        token_copy(Objects::Target(0), CopyExceptions::default()),
        Effect::Mill { player: PlayerRef::Controller, count: Amount::Fixed(2) },
    ]),
).with_text("{2}, {T}: Create a token that's a copy of up to one target artifact token you control. Mill two cards."))
.with_ability(Ability::activated_sorcery(
    vec![
        mana("{1}{W}{U}{B}"),
        Cost::Tap,
        Cost::sacrifice_permanents(artifact_token(), 2, vec![]),
        Cost::exile_cards(ObjectFilter::card_in_graveyard().you_own().any_type(&[CardType::Artifact, CardType::Creature]), 1),
    ],
    vec![],
    token_copy(Objects::ExiledForCost, CopyExceptions { add_types: vec![CardType::Artifact], ..Default::default() }),
).with_text("{1}{W}{U}{B}, {T}, Sacrifice two artifact tokens, Exile an artifact or creature card from your graveyard: Create a token that's a copy of the exiled card, except it's an artifact in addition to its other types. Activate only as a sorcery."))
}
