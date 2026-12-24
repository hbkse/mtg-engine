use crate::ids::FANGKEEPERS_FAMILIAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Enchantment;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fangkeeper's Familiar: Flash
// When this creature enters, choose one —
// • You gain 3 life and surveil 3. (Look at the top three cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
// • Destroy target enchantment.
// • Counter target creature spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FANGKEEPERS_FAMILIAR,
        "Fangkeeper's Familiar",
        "{1}{B}{G}{U}",
        &["Snake"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![],
                    Effect::seq(vec![Effect::gain_life(3), Effect::surveil(3)]),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(Enchantment),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (vec![TargetSpec::creature_spell()], Effect::counter(0)),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• You gain 3 life and surveil 3. (Look at the top three cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)\n• Destroy target enchantment.\n• Counter target creature spell."),
    )
}
