use crate::helpers::*;
use crate::ids::DEATH_MASK_DUPLICANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Death-Mask Duplicant: Imprint — {1}: Exile target creature card from your graveyard.
// As long as a card exiled with this creature has flying, this creature has flying. The same is true for fear, first strike, double strike, haste, landwalk, protection, and trample.
pub fn card() -> CardDefinition {
    let exiled = || ObjectFilter::card_in_exile().exiled_with_source();
    CardDefinition::creature(
        DEATH_MASK_DUPLICANT,
        "Death-Mask Duplicant",
        "{7}",
        &["Shapeshifter"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text("Imprint — {1}: Exile target creature card from your graveyard."),
    )
    .with_ability(Ability::Static(StaticAbility::HasAbilitiesOf {
        from: exiled(),
        activated: false,
        triggered: false,
        protection: true,
        except_loyalty: false,
        except_mana: false,
        any_color_mana: false,
        keywords: vec![
            Keyword::Flying,
            Keyword::Fear,
            Keyword::FirstStrike,
            Keyword::DoubleStrike,
            Keyword::Haste,
            Keyword::Trample,
        ],
        landwalk: true,
        once_each_turn: false,
        to: None,
        loyalty_only: false,
    }))
}
